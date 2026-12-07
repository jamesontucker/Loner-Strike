// One custom weapon's traits: a control for every key gm_customweapons reads from weapons.ini,
// with the game's limits, plain help and the server's problems under the control they're about.
// Sections fold (remembered), every row is the same grid as Creature Studio's.

import { useQuery } from "@tanstack/react-query";
import { useState, type ReactNode } from "react";
import { Segmented } from "../../../ui";
import { useAssetImport } from "../common/AssetImport";
import { ModesField } from "../common/StudioKit";
import { MakeSpriteButton } from "../common/SpriteMaker";
import { listSounds, soundUrl } from "../creatures/creaturesApi";
import { ModelPicker } from "../creatures/Pickers";
import { checkAsset, patternPoints, pelletsFired, type Base, type Limits, type Picked, type Problem, type Weapon } from "./weaponsApi";
import { safeWeapon } from "./safeWeapon";
import { STOCK } from "./stock";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "weapons");

export function Num({ value, onChange, min, max, step = 1, unit, label, sliderMax }: { value: number; onChange: (v: number) => void; min: number; max: number; step?: number; unit?: string; label: string; sliderMax?: number }) {
  const top = sliderMax ?? max;
  return (
    <span className="cs-num">
      <input type="range" min={min} max={top} step={step} value={Number.isFinite(value) ? Math.min(Math.max(value, min), top) : min} aria-label={label} onChange={(e) => onChange(Number(e.target.value))} />
      <input className="search cs-numbox" type="number" min={min} max={max} step={step} value={Number.isFinite(value) ? value : ""} aria-label={tx("number", { label })} onChange={(e) => onChange(e.target.value === "" ? NaN : Number(e.target.value))} />
      {unit && <span className="muted cs-unit">{unit}</span>}
    </span>
  );
}

function Problems({ list }: { list: Problem[] }) {
  if (!list.length) return null;
  return (
    <ul className="cs-problems">
      {list.map((p, i) => (
        <li key={i} className={p.error ? "cs-error" : "cs-warning"}>
          {p.text}
        </li>
      ))}
    </ul>
  );
}

export function Field({ name, note, problems, children, wide }: { name: ReactNode; note?: ReactNode; problems: Problem[]; children: ReactNode; wide?: boolean }) {
  return (
    <div className={wide ? "cs-field ws-wide" : "cs-field"}>
      <div className="cs-label">
        <span className="cs-label-name">{name}</span>
        {note && <span className="cs-label-note">{note}</span>}
      </div>
      <div className="cs-ctl">
        {children}
        <Problems list={problems} />
      </div>
    </div>
  );
}

/** Under a file field: Game (the game's own, nothing to download) or Custom (travels with the
 *  weapon), and what the checks found (a v_ model's missing actions, a bad header, the size). */
export function FileCheck({ path, slot, weapon }: { path: string; slot: string; weapon: string }) {
  const q = useQuery({ queryKey: ["tools", "weapons", "asset", path, slot, weapon], queryFn: () => checkAsset(path, slot, weapon), enabled: !!path.trim(), staleTime: 30_000, retry: false });
  if (!path.trim() || !q.data) return q.isFetching ? <span className="spinner" aria-hidden="true" /> : null;
  const r = q.data;
  return (
    <div className="ws-filecheck">
      {r.custom !== undefined && <span className={r.custom ? "ws-badge custom" : "ws-badge game"}>{r.custom ? tx("file.custom") : tx("file.game")}</span>}
      {r.problems.length > 0 && (
        <ul className="cs-problems">
          {r.problems.map((t, i) => (
            <li key={i} className={r.ok ? "cs-warning" : "cs-error"}>
              {t}
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

const OPEN_KEY = "ls.studio.sections";
const readOpen = (): Record<string, boolean> => {
  try {
    return JSON.parse(localStorage.getItem(OPEN_KEY) || "{}");
  } catch {
    return {};
  }
};
/** Which sections are open: as they were left, else as they start (both studios'). */
export function useOpen() {
  const [left, setLeft] = useState(readOpen);
  const toggle = (k: string, open: boolean) => {
    const next = { ...readOpen(), [k]: open };
    setLeft(next);
    try {
      localStorage.setItem(OPEN_KEY, JSON.stringify(next));
    } catch {
      /* not kept */
    }
  };
  return { isOpen: (k: string, first = true) => left[k] ?? first, toggle };
}

export function Section({ id, title, hint, open, onToggle, problems, children }: { id: string; title: string; /** beside the title: what's inside */ hint?: string; open: boolean; onToggle: (o: boolean) => void; problems: number; children: ReactNode }) {
  return (
    <details
      className="cs-section"
      open={open}
      onToggle={(e) => {
        // (it also fires as the page is first drawn: only what the user did is kept)
        const now = (e.currentTarget as HTMLDetailsElement).open;
        if (now !== open) onToggle(now);
      }}
      data-section={id}
    >
      <summary>
        <span className="cs-section-title">{title}</span>
        {hint && <span className="cs-section-hint">{hint}</span>}
        {problems > 0 && <span className="cs-dot err" title={tx("somethingToFix")} />}
      </summary>
      <div className="cs-fields">{children}</div>
    </details>
  );
}

/** The finer settings of something, folded away until asked for. */
export function More({ label, start = false, children }: { label: string; start?: boolean; children: ReactNode }) {
  const [open, setOpen] = useState(start);
  return (
    <div className="ws-more">
      <button type="button" className="link inline" aria-expanded={open} onClick={() => setOpen(!open)}>
        {open ? "▾" : "▸"} {label}
      </button>
      {open && <div className="cs-fields">{children}</div>}
    </div>
  );
}

/** One or two sounds under sound/: chips with play and remove, a search to add. */
export function SoundField({ value, max, onChange, label }: { value: string; max: number; onChange: (v: string) => void; label: string }) {
  const list = value.split(/\s+/).filter(Boolean);
  const [q, setQ] = useState("");
  const sounds = useQuery({ queryKey: ["tools", "creatures", "sounds"], queryFn: ({ signal }) => listSounds(signal), staleTime: 300_000, enabled: q.length > 1 });
  const found = q.length > 1 ? (sounds.data?.sounds ?? []).filter((s) => s.file.toLowerCase().includes(q.toLowerCase())).slice(0, 8) : [];
  return (
    <div className="ws-sounds">
      {list.map((s, i) => (
        <span key={s + i} className="ws-chip">
          <button type="button" className="link inline" title={tx("play")} onClick={() => void new Audio(soundUrl(s)).play().catch(() => undefined)}>
            ▶
          </button>
          <span className="mono">{s}</span>
          <button type="button" className="link inline" aria-label={tx("removeSound", { s })} onClick={() => onChange(list.filter((_, j) => j !== i).join(" "))}>
            ×
          </button>
        </span>
      ))}
      {list.length < max && (
        <span className="ws-sound-add">
          <input className="search" type="search" placeholder={tx("findSound")} aria-label={label} value={q} onChange={(e) => setQ(e.target.value)} />
          {found.length > 0 && (
            <ul className="ws-sound-list" role="listbox" aria-label={label}>
              {found.map((s) => (
                <li key={s.folder + s.file}>
                  <button type="button" role="option" aria-selected={false} className="link" onClick={() => (onChange([...list, s.file].join(" ")), setQ(""))}>
                    {s.file}
                  </button>
                </li>
              ))}
            </ul>
          )}
          {sounds.isFetching && <span className="spinner" aria-hidden="true" />}
        </span>
      )}
    </div>
  );
}

/** "Make sprite…" (pictures in, a .spr into the game's sprites/custom/), then it's the HUD's. */
function HudSprite({ onPicked }: { onPicked: (path: string) => void }) {
  const imp = useAssetImport("sprite", (path) => onPicked(path));
  return (
    <span className="ws-hud-make">
      <MakeSpriteButton onMade={async (f) => (await imp.importFile(f), true)} />
      <span className="cs-label-note">{tx("hudSize")}</span>
    </span>
  );
}

export function WeaponForm({ w, limits, bases, picked, modes, problems, onChange, readOnly }: { w: Weapon; limits: Limits; bases: Base[]; picked?: Picked; /** this game's modes (the Modes field) */ modes: { id: string; name: string }[]; problems: Problem[]; onChange: (w: Weapon) => void; readOnly?: boolean }) {
  const { isOpen, toggle } = useOpen();
  const set = <K extends keyof Weapon>(k: K, v: Weapon[K]) => onChange({ ...w, [k]: v });
  const r = (k: string) => limits.ranges.find((x) => x.key === k) ?? { min: 0, max: 100, whole: false };
  const p = (k: string) => problems.filter((x) => x.field === k);
  const count = (keys: string[]) => problems.filter((x) => keys.includes(x.field)).length;
  const num = (k: keyof Weapon, opts: { step?: number; unit?: string; sliderMax?: number } = {}) => {
    const lim = r(k as string);
    return <Num value={w[k] as number} onChange={(v) => set(k, v as never)} min={lim.min} max={lim.max} step={opts.step ?? (lim.whole ? 1 : 0.01)} unit={opts.unit} sliderMax={opts.sliderMax} label={tx(`key.${k}`)} />;
  };
  /** a folding section: open at first or not, and always while something in it needs fixing */
  const used = { projectile: w.projectile !== "none" || w.effect !== "none", spread: true, hud: false, files: !!(w.model_v || w.model_p || w.model_w || w.snd_fire || w.snd_reload) } as Record<string, boolean>;
  const fold = (id: string, keys: string[]) => {
    const n = count(keys);
    return { id, problems: n, open: isOpen(id, (used[id] ?? true) || n > 0), onToggle: (o: boolean) => toggle(id, o) };
  };
  const words = (k: string, list: string[]) => list.map((x) => tx(`${k}.${x}`)).join("|");
  const base = bases.find((b) => b.name === picked?.base);
  const pts = patternPoints(w.pattern);
  // (what the hints are worked out from: a number being typed may not be one yet)
  const ok = safeWeapon(w, limits);
  const baseLabel = STOCK.find((x) => x.id === picked?.base)?.label ?? picked?.base ?? "AK-47";
  // an item isn't held or fired: its name, then where it's offered (the rest is in Item and power-up)
  const item = w.more?.kind === "item";
  return (
    <fieldset className="ws-form" disabled={readOnly}>
      {item && (
        <Section {...fold("itemname", ["display"])} title={tx("section.look")}>
          <Field name={tx("key.display")} note={tx("note.display")} problems={p("display")}>
            <input className="search" value={w.display} maxLength={limits.maxDisplay} aria-label={tx("key.display")} onChange={(e) => set("display", e.target.value)} />
          </Field>
        </Section>
      )}
      {!item && (
      <>
      <Section {...fold("look", ["display", "class"])} title={tx("section.look")}>
        <Field name={tx("key.display")} note={tx("note.display")} problems={p("display")}>
          <input className="search" value={w.display} maxLength={limits.maxDisplay} aria-label={tx("key.display")} onChange={(e) => set("display", e.target.value)} />
        </Field>
        <Field name={tx("key.class")} note={tx("note.class")} problems={p("class")}>
          <Segmented label={tx("key.class")} values={limits.classes.join(" ")} labels={words("class", limits.classes)} current={w.class} onPick={(v) => set("class", v)} />
        </Field>
      </Section>

      <Section {...fold("projectile", ["projectile", "proj_speed", "proj_gravity", "proj_model", "effect", "effect_radius", "effect_damage"])} title={tx("section.projectile")}>
        <Field name={tx("key.projectile")} note={tx("note.projectile")} problems={p("projectile")}>
          <select value={w.projectile} aria-label={tx("key.projectile")} onChange={(e) => set("projectile", e.target.value)}>
            {limits.projectiles.map((x) => (
              <option key={x} value={x}>
                {tx(`proj.${x}`)}
              </option>
            ))}
          </select>
        </Field>
        {w.projectile !== "none" && (
          <>
            <Field name={tx("key.proj_speed")} problems={p("proj_speed")}>
              {num("proj_speed", { step: 50, unit: tx("unitsPerSecond") })}
            </Field>
            <Field name={tx("key.proj_gravity")} note={tx("note.proj_gravity")} problems={p("proj_gravity")}>
              {num("proj_gravity", { step: 0.05 })}
            </Field>
            <Field name={tx("key.proj_model")} note={tx("note.proj_model")} problems={p("proj_model")}>
              <ModelPicker single emptyLabel={tx("stockRocket")} clearLabel={tx("useStockRocket")} value={w.proj_model} onChange={(v) => set("proj_model", v)} />
              <FileCheck path={w.proj_model} slot="proj_model" weapon={w.name} />
            </Field>
          </>
        )}
        <Field name={tx("key.effect")} note={tx(`note.effect.${w.effect}`)} problems={p("effect")}>
          <select value={w.effect} aria-label={tx("key.effect")} onChange={(e) => set("effect", e.target.value)}>
            {limits.effects.map((x) => (
              <option key={x} value={x}>
                {tx(`effect.${x}`)}
              </option>
            ))}
          </select>
        </Field>
        {w.effect === "explode" && (
          <Field name={tx("key.effect_radius")} problems={p("effect_radius")}>
            {num("effect_radius", { step: 8, unit: tx("units"), sliderMax: 500 })}
          </Field>
        )}
        {(w.effect === "explode" || w.effect === "fire") && (
          <Field name={tx("key.effect_damage")} note={w.effect === "fire" ? tx("note.fireDamage") : undefined} problems={p("effect_damage")}>
            {num("effect_damage", { step: 1, sliderMax: 300 })}
          </Field>
        )}
      </Section>

      <Section {...fold("damage", ["damage", "headshot", "range_mod", "range"])} title={tx("section.damage")}>
        <Field name={tx("key.damage")} note={tx("note.damage")} problems={p("damage")}>
          {num("damage", { step: 1, sliderMax: 200 })}
        </Field>
        <Field name={tx("key.headshot")} note={tx("note.headshot")} problems={p("headshot")}>
          {num("headshot", { step: 0.1, unit: "×" })}
        </Field>
        <Field name={tx("key.range_mod")} note={tx("note.range_mod", { pct: Math.round(ok.range_mod * 100) })} problems={p("range_mod")}>
          {num("range_mod", { step: 0.01 })}
        </Field>
        <Field name={tx("key.range")} note={tx("note.range", { m: Math.round(ok.range * 0.0254) })} problems={p("range")}>
          {num("range", { step: 16, unit: tx("units") })}
        </Field>
      </Section>

      <Section {...fold("ammo", ["clip", "reserve", "reload"])} title={tx("section.ammo")}>
        <Field name={tx("key.clip")} problems={p("clip")}>
          {num("clip", { sliderMax: 120 })}
        </Field>
        <Field name={tx("key.reserve")} note={tx("note.reserve")} problems={p("reserve")}>
          {num("reserve")}
        </Field>
        <Field name={tx("key.reload")} note={w.class === "shotgun" ? tx("note.reloadShotgun") : undefined} problems={p("reload")}>
          {num("reload", { step: 0.1, unit: tx("seconds") })}
        </Field>
      </Section>

      <Section {...fold("firing", ["fire_mode", "rate", "burst", "recoil", "zoom"])} title={tx("section.firing")}>
        <Field name={tx("key.fire_mode")} note={tx(`note.mode.${w.fire_mode}`)} problems={p("fire_mode")}>
          <Segmented label={tx("key.fire_mode")} values={limits.fireModes.join(" ")} labels={words("mode", limits.fireModes)} current={w.fire_mode} onPick={(v) => set("fire_mode", v)} />
        </Field>
        <Field name={tx("key.rate")} note={tx("note.rate", { rpm: Math.round(60 / ok.rate) })} problems={p("rate")}>
          {num("rate", { step: 0.005, unit: tx("seconds"), sliderMax: 2 })}
        </Field>
        {w.fire_mode === "burst" && (
          <Field name={tx("key.burst")} problems={p("burst")}>
            {num("burst")}
          </Field>
        )}
        <Field name={tx("key.recoil")} note={tx("note.recoil")} problems={p("recoil")}>
          {num("recoil", { step: 0.05, unit: "×" })}
        </Field>
        <Field name={tx("key.zoom")} problems={p("zoom")}>
          <Segmented label={tx("key.zoom")} values="0 1 2" labels={[tx("zoom.0"), tx("zoom.1"), tx("zoom.2")].join("|")} current={String(w.zoom)} onPick={(v) => set("zoom", Number(v))} />
        </Field>
      </Section>

      <Section {...fold("spread", ["spread", "spread_deg", "pellets", "pattern"])} title={tx("section.spread")}>
        <Field name={tx("key.spread")} note={tx(`note.spread.${w.spread}`)} problems={p("spread")}>
          <Segmented label={tx("key.spread")} values={limits.spreads.join(" ")} labels={words("spread", limits.spreads)} current={w.spread} onPick={(v) => set("spread", v)} />
        </Field>
        {w.spread !== "laser" && (
          <Field name={w.spread === "pattern" ? tx("key.spread_deg_pattern") : tx("key.spread_deg")} note={tx("note.spread_deg")} problems={p("spread_deg")}>
            {num("spread_deg", { step: 0.1, unit: "°", sliderMax: 15 })}
          </Field>
        )}
        {w.spread === "cone" && (
          <Field name={tx("key.pellets")} note={tx("note.pellets")} problems={p("pellets")}>
            {num("pellets")}
          </Field>
        )}
        {w.spread === "pattern" && (
          <Field name={tx("key.pattern")} note={tx("note.pattern", { n: pts.length })} problems={p("pattern")}>
            <input className="search mono" value={w.pattern} aria-label={tx("key.pattern")} placeholder="0 0, -3 0, 3 0, 0 3" onChange={(e) => set("pattern", e.target.value)} />
          </Field>
        )}
        <p className="cs-note">{tx("pelletsFired", { count: pelletsFired(ok) })}</p>
      </Section>

      <Section {...fold("files", ["base", "model_v", "model_p", "model_w", "snd_fire", "snd_reload"])} title={tx("section.files")} hint={tx("section.filesHint", { base: baseLabel })}>
        <Field name={tx("key.base")} note={tx("note.base")} problems={p("base")}>
          <select value={w.base} aria-label={tx("key.base")} onChange={(e) => set("base", e.target.value)}>
            <option value="auto">{tx("baseAuto")}</option>
            {bases.map((b) => (
              <option key={b.name} value={b.name}>
                {STOCK.find((x) => x.id === b.name)?.label ?? b.name} ({tx(`class.${b.class}`)})
              </option>
            ))}
          </select>
          {picked && (
            <span className="cs-label-note">
              {picked.auto ? tx("pickedAuto", { base: baseLabel }) : tx("pickedYours", { base: baseLabel })}
              {base && ` ${tx("baseSlot", { slot: base.slot === 0 ? tx("slotPrimary") : tx("slotSecondary") })}`}
            </span>
          )}
        </Field>
        <Field name={tx("key.model_v")} note={tx("note.model_v", { base: baseLabel })} problems={p("model_v")}>
          <ModelPicker single emptyLabel={tx("theBases", { base: baseLabel })} clearLabel={tx("useBaseModel")} value={w.model_v} onChange={(v) => set("model_v", v)} />
          <FileCheck path={w.model_v} slot="model_v" weapon={w.name} />
        </Field>
        <Field name={tx("key.model_p")} note={tx("note.model_p", { base: baseLabel })} problems={p("model_p")}>
          <ModelPicker single emptyLabel={tx("theBases", { base: baseLabel })} clearLabel={tx("useBaseModel")} value={w.model_p} onChange={(v) => set("model_p", v)} />
          <FileCheck path={w.model_p} slot="model_p" weapon={w.name} />
        </Field>
        <Field name={tx("key.model_w")} note={tx("note.model_w", { base: baseLabel })} problems={p("model_w")}>
          <ModelPicker single emptyLabel={tx("theBases", { base: baseLabel })} clearLabel={tx("useBaseModel")} value={w.model_w} onChange={(v) => set("model_w", v)} />
          <FileCheck path={w.model_w} slot="model_w" weapon={w.name} />
        </Field>
        <Field name={tx("key.snd_fire")} note={tx("note.snd_fire", { base: baseLabel })} problems={p("snd_fire")}>
          <SoundField value={w.snd_fire} max={2} label={tx("key.snd_fire")} onChange={(v) => set("snd_fire", v)} />
        </Field>
        <Field name={tx("key.snd_reload")} problems={p("snd_reload")}>
          <SoundField value={w.snd_reload} max={1} label={tx("key.snd_reload")} onChange={(v) => set("snd_reload", v)} />
        </Field>
      </Section>

      </>
      )}
      <Section {...fold("buying", ["cost", "ammo_cost", "team", "modes", "speed"])} title={tx("section.buying")}>
        <Field name={tx("key.cost")} problems={p("cost")}>
          {num("cost", { step: 50, unit: "$", sliderMax: 10000 })}
        </Field>
        {!item && (
          <Field name={tx("key.ammo_cost")} note={tx("note.ammo_cost")} problems={p("ammo_cost")}>
            {num("ammo_cost", { step: 10, unit: "$", sliderMax: 500 })}
          </Field>
        )}
        <Field name={tx("key.team")} problems={p("team")}>
          <Segmented label={tx("key.team")} values={limits.teams.join(" ")} labels={words("team", limits.teams)} current={w.team} onPick={(v) => set("team", v)} />
        </Field>
        <Field name={tx("key.modes")} note={tx("note.modes")} problems={p("modes")}>
          <ModesField value={w.modes} modes={modes} label={tx("key.modes")} empty={tx("modesAll")} onChange={(v) => set("modes", v)} />
        </Field>
        {!item && (
          <Field name={tx("key.speed")} note={tx("note.speed", { base: base?.speed ?? 250 })} problems={p("speed")}>
            {num("speed", { step: 1, unit: tx("unitsPerSecond") })}
          </Field>
        )}
      </Section>

      {!item && (
      <Section {...fold("hud", ["hud"])} title={tx("section.hud")}>
        <Field name={tx("key.hud")} note={tx("note.hud")} problems={p("hud")}>
          <input className="search mono" value={w.hud} aria-label={tx("key.hud")} placeholder={tx("hudBase", { base: baseLabel })} onChange={(e) => set("hud", e.target.value)} />
          <HudSprite onPicked={(path) => set("hud", path)} />
          <FileCheck path={w.hud} slot="hud" weapon={w.name} />
        </Field>
        <p className="cs-note">{tx("killIconNote")}</p>
      </Section>
      )}
    </fieldset>
  );
}
