// One creature type's form: a control for every key the bot brain reads from creatures.ini,
// with the game's limits, plain help and the server's problems under the control they're about.
// Sections fold (remembered); every row is the same grid: name and help on the left, the
// control on the right, so controls line up down the page.

import { useState, type ReactNode } from "react";
import { Segmented, Switch } from "../../../ui";
import { pairsOf, RESIST_CLASSES, type Checked, type Creature, type Limits, type ModelLook, type Problem, type Vec3 } from "./creaturesApi";
import { WeaponPicker } from "../common/WeaponPicker";
import { HatesPicker, ModelPicker, SoundTable } from "./Pickers";
import { ANIM_WORDS, ATTACK_WORDS, BEHAVIOUR_WORDS, BLOOD_WORDS, CATEGORY_WORDS, TARGET_WORDS, aggressionWords } from "./words";
import { tr, Trans, type Vars, serverText } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "creatures");

export const hex = (c: Vec3) => "#" + c.map((v) => Math.round(Math.max(0, Math.min(255, v))).toString(16).padStart(2, "0")).join("");
const rgb = (h: string): Vec3 => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16) || 0) as Vec3;
export const isOff = (c: Vec3) => c.every((v) => v === 0);

/** A slider and a number box for one value, within the game's range. */
function Num({ value, onChange, min, max, step = 1, unit, label, sliderMax }: { value: number; onChange: (v: number) => void; min: number; max: number; step?: number; unit?: string; label: string; sliderMax?: number }) {
  const top = sliderMax ?? max;
  return (
    <span className="cs-num">
      <input type="range" min={min} max={top} step={step} value={Number.isFinite(value) ? Math.min(Math.max(value, min), top) : min} aria-label={label} onChange={(e) => onChange(Number(e.target.value))} />
      <input className="search cs-numbox" type="number" min={min} max={max} step={step} value={Number.isFinite(value) ? value : ""} aria-label={tx("number", { label })} onChange={(e) => onChange(e.target.value === "" ? NaN : Number(e.target.value))} />
      {unit && <span className="muted cs-unit">{unit}</span>}
    </span>
  );
}

/** A few common values and Custom (a number box) for one value. */
function Presets({ value, options, onChange, min, max, step = 1, unit, label }: { value: number; options: number[]; onChange: (v: number) => void; min: number; max: number; step?: number; unit?: string; label: string }) {
  const preset = options.includes(value);
  const [custom, setCustom] = useState(!preset);
  const showBox = custom || !preset;
  return (
    <span className="cs-inline cs-presets">
      <Segmented label={label} values={[...options.map(String), "custom"]} labels={[...options.map(String), tx("fly.custom")]} current={showBox ? "custom" : String(value)} onPick={(v) => (v === "custom" ? setCustom(true) : (setCustom(false), onChange(Number(v))))} />
      {showBox && <input className="search cs-numbox" type="number" min={min} max={max} step={step} value={Number.isFinite(value) ? value : ""} aria-label={tx("number", { label })} onChange={(e) => onChange(e.target.value === "" ? NaN : Number(e.target.value))} />}
      {showBox && unit && <span className="muted cs-unit">{unit}</span>}
    </span>
  );
}

/** Two numbers (a range: hover range, flock) from a few common pairs, or Custom (two boxes). */
function PairPresets({ value, options, onChange, min, max, step = 1, unit, label }: { value: [number, number]; options: { pair: [number, number]; label: string }[]; onChange: (v: [number, number]) => void; min: number; max: number; step?: number; unit?: string; label: string }) {
  const key = (p: [number, number]) => `${p[0]}-${p[1]}`;
  const preset = options.some((o) => key(o.pair) === key(value));
  const [custom, setCustom] = useState(!preset);
  const showBox = custom || !preset;
  const box = (i: 0 | 1, name: string) => (
    <input className="search cs-numbox" type="number" min={min} max={max} step={step} value={Number.isFinite(value[i]) ? value[i] : ""} aria-label={name} onChange={(e) => {
      const v = e.target.value === "" ? NaN : Number(e.target.value);
      onChange(i === 0 ? [v, value[1]] : [value[0], v]);
    }} />
  );
  return (
    <span className="cs-inline cs-presets">
      <Segmented label={label} values={[...options.map((o) => key(o.pair)), "custom"]} labels={[...options.map((o) => o.label), tx("fly.custom")]} current={showBox ? "custom" : key(value)} onPick={(v) => {
        if (v === "custom") return setCustom(true);
        setCustom(false);
        const o = options.find((x) => key(x.pair) === v);
        if (o) onChange([...o.pair]);
      }} />
      {showBox && (
        <span className="cs-inline">
          {box(0, tx("fly.from", { label }))}
          <span className="muted">–</span>
          {box(1, tx("fly.to", { label }))}
          {unit && <span className="muted cs-unit">{unit}</span>}
        </span>
      )}
    </span>
  );
}

/** Projectile sprites Half-Life has (valve/sprites) that read as a shot. */
const SPRITES = ["sprites/xspark4.spr", "sprites/bigspit.spr", "sprites/hotglow.spr", "sprites/glow01.spr", "sprites/xspark1.spr"];

function Problems({ list }: { list: Problem[] }) {
  if (!list.length) return null;
  return (
    <ul className="cs-problems">
      {list.map((p, i) => (
        <li key={i} className={p.error ? "cs-error" : "cs-warning"}>
          {serverText(p, "text")}
        </li>
      ))}
    </ul>
  );
}

/** One row of the grid. */
function Field({ name, note, problems, children }: { name: ReactNode; note?: ReactNode; problems: Problem[]; children: ReactNode }) {
  return (
    <div className="cs-field">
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

const DROP_STOCK: [string, string][] = ["", "ak47", "m4a1", "awp", "mp5navy", "m3", "deagle", "usp", "vesthelm", "hegrenade"].map((x) => [x, x || tx("dropNothing")]);

/** What it drops (up to 4, each with its chance) and how much each weapon class hurts it. */
function WeaponsSection({ t, set, problems }: { t: Creature; set: <K extends keyof Creature>(k: K, v: Creature[K]) => void; problems: Problem[] }) {
  const drops = pairsOf(t.drops);
  const rows: [string, string][] = drops.length < 4 ? [...drops, ["", "25"]] : drops;
  const writeDrops = (next: [string, string][]) => set("drops", next.filter(([i]) => i).map(([i, c]) => `${i} ${c}`).join(" "));
  const resist = new Map(pairsOf(t.resist));
  const writeResist = (cls: string, v: string) => {
    const m = new Map(resist);
    if (v === "" || Number(v) === 1) m.delete(cls);
    else m.set(cls, v);
    set("resist", RESIST_CLASSES.filter((c) => m.has(c)).map((c) => `${c} ${m.get(c)}`).join(" "));
  };
  return (
    <>
      <Field name={tx("drops")} note={tx("dropsNote")} problems={problems.filter((x) => x.field === "drops")}>
        <div className="cs-drops" data-testid="cs-drops">
          {rows.map(([item, chance], i) => (
            <span className="cs-inline" key={i}>
              <WeaponPicker className="cs-drop-pick" label={tx("dropItem", { n: i + 1 })} value={item} stock={DROP_STOCK} onChange={(v) => writeDrops(rows.map((r, j) => (j === i ? [v, r[1]] : r)))} />
              <input className="search cs-numbox" type="number" min={1} max={100} value={chance} aria-label={tx("dropChance", { n: i + 1 })} onChange={(e) => writeDrops(rows.map((r, j) => (j === i ? [r[0], String(Math.max(1, Math.min(100, Math.round(Number(e.target.value) || 1))))] : r)))} />
              <span className="muted cs-unit">%</span>
            </span>
          ))}
        </div>
      </Field>
      <Field name={tx("resist")} note={tx("resistNote")} problems={problems.filter((x) => x.field === "resist")}>
        <div className="cs-resist" data-testid="cs-resist">
          {RESIST_CLASSES.map((c) => (
            <label className="cs-inline" key={c}>
              <span className="cs-resist-name">{tx(`class.${c}`)}</span>
              <input className="search cs-numbox" type="number" min={0} max={4} step={0.25} placeholder="1" value={resist.get(c) ?? ""} aria-label={tx("resistTimes", { cls: tx(`class.${c}`) })} onChange={(e) => writeResist(c, e.target.value)} />
              <span className="muted cs-unit">×</span>
            </label>
          ))}
        </div>
      </Field>
    </>
  );
}

const OPEN_KEY = "ls.creatures.sections";
function useOpen() {
  const [closed, setClosed] = useState<string[]>(() => {
    try {
      return JSON.parse(localStorage.getItem(OPEN_KEY) || '["finerPoints"]');
    } catch {
      return ["finerPoints"];
    }
  });
  const toggle = (k: string, open: boolean) => {
    const next = open ? closed.filter((x) => x !== k) : [...closed, k];
    setClosed(next);
    try {
      localStorage.setItem(OPEN_KEY, JSON.stringify(next));
    } catch {
      /* not kept */
    }
  };
  return { isOpen: (k: string) => !closed.includes(k), toggle };
}

function Section({ title, hint, open, onToggle, problems, children }: { title: string; hint?: string; open: boolean; onToggle: (o: boolean) => void; problems: number; children: ReactNode }) {
  return (
    <details className="cs-section" open={open} onToggle={(e) => onToggle((e.currentTarget as HTMLDetailsElement).open)}>
      <summary>
        <span className="cs-section-title">{title}</span>
        {hint && !open && <span className="muted cs-section-hint">{hint}</span>}
        {problems > 0 && <span className="cs-dot err" title={tx("somethingFixHere")} />}
      </summary>
      <div className="cs-fields">{children}</div>
    </details>
  );
}

const SND_KEYS = ["snd_idle", "snd_alert", "snd_attack", "snd_hit", "snd_miss", "snd_pain", "snd_die", "snd_fly"];
const ANIM_KEYS = ["anim_idle", "anim_walk", "anim_run", "anim_attack", "anim_flinch", "anim_die", "anim_roost"];
/** fly-only: the roost animation (7th) and the wing sound (8th) */
const ROOST_ANIM = 6;
const FLY_SND = 7;

export function TypeForm({ t, isNew, builtin, limits, problems, checked, look, onChange }: {
  t: Creature;
  isNew: boolean;
  builtin: boolean;
  limits: Limits;
  problems: Problem[];
  checked: Checked | null;
  look: ModelLook | undefined;
  onChange: (t: Creature) => void;
}) {
  const { isOpen, toggle } = useOpen();
  const r = (k: string) => limits.ranges.find((x) => x.key === k) ?? { min: 0, max: 1000 };
  const set = <K extends keyof Creature>(k: K, v: Creature[K]) => onChange({ ...t, [k]: v });
  const p = (...fields: string[]) => problems.filter((x) => fields.includes(x.field));
  const count = (...fields: string[]) => p(...fields).filter((x) => x.error).length;
  const n = (k: keyof Creature, label: string, opts: { step?: number; unit?: string; sliderMax?: number } = {}) => (
    <Num value={t[k] as number} onChange={(v) => set(k, v as never)} min={r(k).min} max={r(k).max} label={label} {...opts} />
  );
  // id: its title's key (section.<id>), and what's kept to remember it closed
  const sec = (id: string, hint: string, fields: string[], body: ReactNode) => (
    <Section title={tx(`section.${id}`)} hint={hint} open={isOpen(id)} onToggle={(o) => toggle(id, o)} problems={count(...fields)}>
      {body}
    </Section>
  );
  const width = Math.round(t.hull_max[0] - t.hull_min[0]);
  const height = Math.round(t.hull_max[2] - t.hull_min[2]);
  const seqNames = look?.sequences?.map((s) => s.name) ?? [];
  const ranged = t.attack === "ranged";
  const flies = t.movement === "fly";
  const pair = (k: "hover_range" | "flock", v: [number, number]) => set(k, v);
  // (notes about keys whose rows are hidden: under the row that hides them, each once)
  const once = (l: Problem[]) => l.filter((x, i) => l.findIndex((y) => y.text === x.text) === i);
  const hoverShown = t.attack !== "melee" || t.hover_range[0] !== 0 || t.hover_range[1] !== 0;

  return (
    <div className="cs-form">
      <Problems list={p("", "base")} />
      {sec("nameKind", `${t.name} · ${CATEGORY_WORDS()[t.category] ?? t.category}`, ["name", "display", "category"], (
        <>
          <Field name={tx("typeName")} note={builtin ? tx("builtNameStays") : isNew ? tx("smallLettersDigitsModes") : tx("duplicateRenameSavedType")} problems={p("name")}>
            <input className="search cs-name" value={t.name} maxLength={limits.maxName} disabled={!isNew} aria-label={tx("typeName")} spellCheck={false} onChange={(e) => set("name", e.target.value.toLowerCase().replace(/[^a-z0-9_]/g, "_"))} />
          </Field>
          <Field name={tx("shownName")} note={tx("studioModesGameItself")} problems={p("display")}>
            <input className="search cs-name" value={t.display} maxLength={limits.maxDisplay} aria-label={tx("shownName")} onChange={(e) => set("display", e.target.value)} />
          </Field>
          <Field name={tx("kind")} note={tx("botsWeighBossRanged")} problems={p("category")}>
            <Segmented label={tx("kind")} values={limits.categories.join(" ")} labels={limits.categories.map((c) => CATEGORY_WORDS()[c] ?? c).join("|")} current={t.category} onPick={(v) => set("category", v)} />
          </Field>
          {t.base && (
            <Field name={tx("startsAlt")} note={tx("dontSetComesType")} problems={[]}>
              <code>{t.base}</code>
            </Field>
          )}
        </>
      ))}

      {sec("look", t.model.split(/\s+/)[0]?.replace(/^models\//, "") ?? "", ["model", "glow", "scale", "blood"], (
        <>
          <Field name={tx("model")} note={tx("halfLifeStyleModels")} problems={p("model")}>
            <ModelPicker value={t.model} onChange={(v) => set("model", v)} report={checked?.models ?? look?.report} />
          </Field>
          <Field name={tx("tint")} note={tx("glowShellOverModel")} problems={p("glow")}>
            <span className="cs-inline">
              <Switch on={!isOff(t.glow)} onChange={(on) => set("glow", on ? [160, 40, 40] : [0, 0, 0])} label={tx("tinted")} />
              {!isOff(t.glow) && <input type="color" value={hex(t.glow)} aria-label={tx("tintColor")} onChange={(e) => set("glow", rgb(e.target.value))} />}
            </span>
          </Field>
          <Field name={tx("size")} note={tx("looksStillFitsPlayer")} problems={p("scale")}>
            {n("scale", tx("size"), { step: 0.05, unit: "×" })}
          </Field>
          <Field name={tx("blood")} problems={p("blood")}>
            <Segmented label={tx("blood")} values="red yellow none" labels={Object.values(BLOOD_WORDS()).join("|")} current={t.blood} onPick={(v) => set("blood", v)} />
          </Field>
        </>
      ))}

      {sec("healthSpeed", !t.moves ? tx("hint.healthStill", { hp: t.hp }) : flies ? tx("hint.healthFlies", { hp: t.hp, speed: t.speed }) : tx("hint.healthRuns", { hp: t.hp, speed: t.speed }), ["hp", "moves", "speed", "walk_speed", "movement", "cruise_height", "hover_range", "roost", "flock"], (
        <>
          <Field name={tx("health")} note={tx("playerHas")} problems={p("hp")}>
            {n("hp", tx("health"), { sliderMax: 5000, step: 5 })}
          </Field>
          <Field name={tx("moves")} note={!t.moves ? tx("staysPutTurret") : flies ? tx("fly.movesNote") : tx("walksRuns")} problems={p("moves")}>
            <Switch on={t.moves} onChange={(v) => set("moves", v)} label={tx("moves")} />
          </Field>
          {t.moves && (
            <>
              {/* (a flier: its own speeds in the air, no ground run or walk) */}
              <Field name={flies ? tx("fly.chaseSpeed") : tx("runningSpeed")} note={flies ? (ranged ? tx("fly.chaseSpeedRanged") : tx("fly.chaseSpeedNote")) : look?.noRun ? tx("modelNoRunOwn") : tx("playerKnifeRuns")} problems={p("speed")}>
                {n("speed", flies ? tx("fly.chaseSpeed") : tx("runningSpeed"), { sliderMax: 600, unit: "u/s" })}
              </Field>
              <Field name={flies ? tx("fly.idleSpeed") : tx("walkingSpeed")} note={flies ? tx("fly.idleSpeedNote") : tx("nobodyGo")} problems={p("walk_speed")}>
                {n("walk_speed", flies ? tx("fly.idleSpeed") : tx("walkingSpeed"), { sliderMax: 400, unit: "u/s" })}
              </Field>
            </>
          )}
          <Field name={tx("fly.movement")} note={flies ? tx("fly.flyNote") : tx("fly.walkNote")} problems={once(flies ? p("movement") : p("movement", "cruise_height", "hover_range", "roost", "flock", "snd_fly"))}>
            <Segmented label={tx("fly.movement")} values="walk fly" labels={[tx("fly.walk"), tx("fly.fly")]} current={t.movement} onPick={(v) => set("movement", v)} />
          </Field>
          {flies && (
            <>
              <Field name={tx("fly.cruiseHeight")} note={tx("fly.cruiseNote")} problems={p("cruise_height")}>
                <Presets key={`cruise:${t.name}`} value={t.cruise_height} options={[64, 128, 256]} onChange={(v) => set("cruise_height", v)} min={r("cruise_height").min} max={r("cruise_height").max} unit="u" label={tx("fly.cruiseHeight")} />
              </Field>
              {hoverShown && (
                <Field name={tx("fly.hoverRange")} note={tx("fly.hoverNote")} problems={p("hover_range")}>
                  <PairPresets key={`hover:${t.name}`} value={t.hover_range} options={[{ pair: [0, 0], label: tx("fly.hoverAuto") }, { pair: [200, 500], label: "200-500" }, { pair: [300, 700], label: "300-700" }]} onChange={(v) => pair("hover_range", v)} min={r("hover_range").min} max={r("hover_range").max} step={25} unit="u" label={tx("fly.hoverRange")} />
                </Field>
              )}
              <Field name={tx("fly.roost")} note={tx("fly.roostNote")} problems={p("roost")}>
                <Segmented label={tx("fly.roost")} values="1 0" labels={[tx("fly.on"), tx("fly.off")]} current={t.roost ? "1" : "0"} onPick={(v) => set("roost", v === "1")} />
              </Field>
              <Field name={tx("fly.flock")} note={tx("fly.flockNote")} problems={p("flock")}>
                <PairPresets key={`flock:${t.name}`} value={t.flock} options={[{ pair: [1, 1], label: "1" }, { pair: [3, 5], label: "3-5" }]} onChange={(v) => pair("flock", v)} min={r("flock").min} max={r("flock").max} label={tx("fly.flock")} />
              </Field>
            </>
          )}
        </>
      ))}

      {sec("senses", tx("hint.sees", { units: t.detect_radius }), ["aggression", "detect_radius", "detect_fov", "hearing"], (
        <>
          <Field name={tx("aggression")} note={aggressionWords(t.aggression)} problems={p("aggression")}>
            {n("aggression", tx("aggression"), { step: 0.05 })}
          </Field>
          <Field name={tx("sees")} note={tx("n15FarOnce")} problems={p("detect_radius")}>
            {n("detect_radius", tx("sees"), { sliderMax: 4000, step: 50, unit: "u" })}
          </Field>
          <Field name={tx("viewCone")} note={t.detect_fov >= 360 ? tx("seesAllRound") : tx("wideLooksAhead")} problems={p("detect_fov")}>
            {n("detect_fov", tx("viewCone"), { step: 5, unit: "°" })}
          </Field>
          <Field name={tx("hearing")} note={t.hearing === 0 ? tx("deaf") : tx("n1HearsBotHears")} problems={p("hearing")}>
            {n("hearing", tx("hearing"), { step: 0.1, sliderMax: 3, unit: "×" })}
          </Field>
        </>
      ))}

      {sec("attack", t.attack === "none" ? tx("hint.neverAttacks") : tx(t.attack === "ranged" ? "damageRanged" : "damageMelee", { damage: t.damage }), ["attack", "damage", "attack_range", "attack_rate", "attack_delay", "spread", "projectile", "projectile_speed", "projectile_sprite", "volley"], (
        <>
          <Field name={tx("attack")} note={ranged ? tx("shootsTraceTracer") : t.attack === "melee" ? tx("hitsCloseAfterWind") : tx("neverAttacks")} problems={ranged ? p("attack") : p("attack", "projectile", "volley")}>
            <Segmented label={tx("attack")} values={limits.attacks.join(" ")} labels={limits.attacks.map((a) => ATTACK_WORDS()[a] ?? a).join("|")} current={t.attack} onPick={(v) => set("attack", v)} />
          </Field>
          {t.attack !== "none" && (
            <>
              <Field name={tx("damageAlt")} note={tx("perHitShot")} problems={p("damage")}>
                {n("damage", tx("damageAlt"), { sliderMax: 150 })}
              </Field>
              <Field name={tx("reach")} note={ranged ? tx("farShoots") : tx("closeMust")} problems={p("attack_range")}>
                {n("attack_range", tx("reach"), { sliderMax: ranged ? 3000 : 200, unit: "u" })}
              </Field>
              <Field name={tx("attacksSecond")} problems={p("attack_rate")}>
                {n("attack_rate", tx("attacksSecond"), { step: 0.1, sliderMax: 6 })}
              </Field>
              <Field name={tx("windUp")} note={tx("timeDodgeBeforeLands")} problems={p("attack_delay")}>
                {n("attack_delay", tx("windUp"), { step: 0.05, unit: "s" })}
              </Field>
              {ranged && (
                <Field name={tx("spread")} note={tx("n0NeverMisses")} problems={p("spread")}>
                  {n("spread", tx("spread"), { step: 0.5, unit: "°" })}
                </Field>
              )}
              {ranged && (
                <>
                  <Field name={tx("fly.volley")} note={tx("fly.volleyNote")} problems={p("volley")}>
                    {n("volley", tx("fly.volley"), { unit: tx("fly.shots") })}
                  </Field>
                  <Field name={tx("fly.projectile")} note={tx("fly.projectileNote")} problems={p("projectile")}>
                    <Segmented label={tx("fly.projectile")} values="1 0" labels={[tx("fly.on"), tx("fly.projectileOff")]} current={t.projectile ? "1" : "0"} onPick={(v) => set("projectile", v === "1")} />
                  </Field>
                  {t.projectile && (
                    <>
                      <Field name={tx("fly.projectileSpeed")} note={tx("fly.projectileSpeedNote")} problems={p("projectile_speed")}>
                        {n("projectile_speed", tx("fly.projectileSpeed"), { step: 10, sliderMax: 1500, unit: "u/s" })}
                      </Field>
                      <Field name={tx("fly.projectileSprite")} note={checked?.sprite && !checked.sprite.found ? tx("fly.spriteMissing") : tx("fly.spriteNote")} problems={p("projectile_sprite")}>
                        <select value={t.projectile_sprite || SPRITES[0]} aria-label={tx("fly.projectileSprite")} onChange={(e) => set("projectile_sprite", e.target.value)}>
                          {[...(SPRITES.includes(t.projectile_sprite) || !t.projectile_sprite ? [] : [t.projectile_sprite]), ...SPRITES].map((x) => (
                            <option key={x} value={x}>
                              {x.replace(/^sprites\//, "")}
                            </option>
                          ))}
                        </select>
                      </Field>
                    </>
                  )}
                </>
              )}
            </>
          )}
        </>
      ))}

      {sec("behavior", BEHAVIOUR_WORDS()[t.behaviour]?.label ?? t.behaviour, ["behaviour", "radius", "target", "hates", "friendly", "flee_hp", "flee_home", "respawn", "corpse_time"], (
        <>
          <Field name={tx("does")} note={BEHAVIOUR_WORDS()[t.behaviour]?.help} problems={p("behaviour")}>
            <select value={t.behaviour} aria-label={tx("behavior")} onChange={(e) => set("behaviour", e.target.value)}>
              {limits.behaviours.map((b) => (
                <option key={b} value={b}>
                  {BEHAVIOUR_WORDS()[b]?.label ?? b}
                </option>
              ))}
            </select>
          </Field>
          {["wander", "patrol", "guard"].includes(t.behaviour) && (
            <Field name={tx("homeRange")} note={tx("farSpotGoes")} problems={p("radius")}>
              {n("radius", tx("homeRange"), { sliderMax: 2000, step: 25, unit: "u" })}
            </Field>
          )}
          <Field name={tx("goes")} note={TARGET_WORDS()[t.target]?.help} problems={p("target")}>
            <select value={t.target} aria-label={tx("goes")} onChange={(e) => set("target", e.target.value)}>
              {limits.targets.map((x) => (
                <option key={x} value={x}>
                  {TARGET_WORDS()[x]?.label ?? x}
                </option>
              ))}
            </select>
          </Field>
          <Field name={tx("playersSide")} note={t.friendly ? tx("shootsCreaturesCreaturesAttack") : tx("offEnemyLikeRest")} problems={p("friendly")}>
            <Switch on={t.friendly} onChange={(v) => set("friendly", v)} label={tx("friendly")} />
          </Field>
          {!t.friendly && (
            <Field name={tx("enemies")} note={tx("modesSetPerCreature")} problems={p("hates")}>
              <HatesPicker value={t.hates} onChange={(v) => set("hates", v)} />
            </Field>
          )}
          <Field name={tx("runsHurt")} note={t.flee_hp > 0 ? tx("belowHealthComesBack", { round: Math.round(t.flee_hp * 100) }) : tx("neverRuns")} problems={p("flee_hp")}>
            <Num value={Math.round(t.flee_hp * 100)} onChange={(v) => set("flee_hp", v / 100)} min={0} max={100} unit="%" label={tx("runsHurt")} />
          </Field>
          {t.flee_hp > 0 && (
            <Field name={tx("runsHome")} note={t.flee_home ? tx("backTowardCameFight") : tx("anywhereAwayThreatMay")} problems={p("flee_home")}>
              <Switch on={t.flee_home} onChange={(v) => set("flee_home", v)} label={tx("runsHome")} />
            </Field>
          )}
          <Field name={tx("comesBack")} note={t.respawn > 0 ? tx("homeCreaturesPlacedMap") : tx("neverMapPlacedOnes")} problems={p("respawn")}>
            {n("respawn", tx("comesBack"), { sliderMax: 300, unit: "s" })}
          </Field>
          <Field name={tx("bodyStays")} problems={p("corpse_time")}>
            {n("corpse_time", tx("bodyStays"), { unit: "s" })}
          </Field>
        </>
      ))}

      {sec("tiersEnrage", t.enrage_below > 0 ? tx("hint.enragedBelow", { percent: Math.round(t.enrage_below * 100) }) : tx("hint.neverEnraged"), ["enrage_below", "enrage_speed", "enrage_damage", "enrage_anim", "tier2_skin", "tier2_body", "tier2_hp", "tier3_skin", "tier3_body", "tier3_hp"], (
        <>
          <Field name={tx("enragedHurt")} note={t.enrage_below > 0 ? tx("belowHealthDeepRoar", { round: Math.round(t.enrage_below * 100) }) : tx("neverHeavies")} problems={p("enrage_below")}>
            <Num value={Math.round(t.enrage_below * 100)} onChange={(v) => set("enrage_below", v / 100)} min={0} max={95} unit="%" label={tx("enragedHurt")} />
          </Field>
          {t.enrage_below > 0 && (
            <>
              <Field name={tx("enragedSpeed")} note={tx("timesSpeeds")} problems={p("enrage_speed")}>
                {n("enrage_speed", tx("enragedSpeed"), { step: 0.05, unit: "×" })}
              </Field>
              <Field name={tx("enragedDamage")} note={tx("timesDamage")} problems={p("enrage_damage")}>
                {n("enrage_damage", tx("enragedDamage"), { step: 0.05, unit: "×" })}
              </Field>
              <Field name={tx("enragedQuickness")} note={tx("timesAttackRateFast")} problems={p("enrage_anim")}>
                {n("enrage_anim", tx("enragedQuickness"), { step: 0.05, unit: "×" })}
              </Field>
            </>
          )}
          <p className="cs-note">{tx("modesSpawnTougherTiers")}</p>
          {([2, 3] as const).map((tier) => (
            <Field key={tier} name={tx("tier", { tier })} note={tx("skinBody1Own")} problems={p(`tier${tier}_skin`, `tier${tier}_body`, `tier${tier}_hp`)}>
              <span className="cs-inline">
                <label className="cs-inline">
                  {tx("skin")}
                  <input className="search cs-numbox" type="number" min={-1} max={255} value={t[`tier${tier}_skin`]} aria-label={tx("tierSkin", { tier })} onChange={(e) => set(`tier${tier}_skin`, Number(e.target.value))} />
                </label>
                <label className="cs-inline">
                  {tx("body")}
                  <input className="search cs-numbox" type="number" min={-1} max={255} value={t[`tier${tier}_body`]} aria-label={tx("tierBody", { tier })} onChange={(e) => set(`tier${tier}_body`, Number(e.target.value))} />
                </label>
                <label className="cs-inline">
                  {tx("healthAlt")}
                  <input className="search cs-numbox" type="number" min={0.1} max={20} step={0.1} value={t[`tier${tier}_hp`]} aria-label={tx("tierHealthTimes", { tier })} onChange={(e) => set(`tier${tier}_hp`, Number(e.target.value))} />
                </label>
              </span>
            </Field>
          ))}
        </>
      ))}

      {sec("sounds", flies ? tx("fly.eventsSounds", { count: t.snd.filter((s) => s.trim()).length, total: SND_KEYS.length }) : tx("n7EventsSounds", { count: t.snd.slice(0, FLY_SND).filter((s) => s.trim()).length }), SND_KEYS, <SoundTable snd={t.snd} shown={flies || t.snd[FLY_SND] ? SND_KEYS.length : FLY_SND} reports={checked?.sounds} onChange={(snd) => onChange({ ...t, snd })} />)}

      {sec("rewards", tx("hint.rewards", { money: t.money, score: t.frags }), ["money", "frags"], (
        <>
          <Field name={tx("money")} note={tx("whoeverKillsLastStand")} problems={p("money")}>
            {n("money", tx("money"), { sliderMax: 3000, step: 50, unit: "$" })}
          </Field>
          <Field name={tx("score")} note={tx("onlyLsCreatureFrags")} problems={p("frags")}>
            {n("frags", tx("score"), { sliderMax: 20 })}
          </Field>
        </>
      ))}

      {sec("weapons", tx("hint.weapons", { drops: pairsOf(t.drops).length, resists: pairsOf(t.resist).length }), ["drops", "resist"], <WeaponsSection t={t} set={set} problems={p("drops", "resist")} />)}

      {sec("finerPoints", tx("hint.finerPoints"), [...ANIM_KEYS, "hull_min", "hull_max", "skin", "body", "fallback_glow", "head_damage"], (
        <>
          {ANIM_WORDS().map((a, i) => (i === ROOST_ANIM && !flies && !t.anim[i] ? null :
            <Field key={a} name={tx("animation", { a })} note={look?.picks?.[i]?.seq != null && !t.anim[i] ? tx("gamePlays", { name: look.sequences?.[look.picks[i].seq!]?.name ?? "" }) : undefined} problems={p(ANIM_KEYS[i])}>
              <select value={t.anim[i]} aria-label={tx("animation", { a })} onChange={(e) => onChange({ ...t, anim: t.anim.map((x, j) => (j === i ? e.target.value : x)) })}>
                <option value="">{tx("pickedGame")}</option>
                {t.anim[i] && !seqNames.includes(t.anim[i]) && <option value={t.anim[i]}><Trans t={tx} k="notInThisModel" vars={{ animation: t.anim[i] }} /></option>}
                {seqNames.map((s, k) => (
                  <option key={s + k} value={s}>
                    {s}
                  </option>
                ))}
              </select>
            </Field>
          ))}
          <Field name={tx("bodySize")} note={tx("wallsBulletsMeetMost")} problems={p("hull_min", "hull_max")}>
            <span className="cs-inline">
              <label className="cs-inline">
                {tx("width")}
                <input className="search cs-numbox" type="number" min={8} max={32} value={width} aria-label={tx("width")} onChange={(e) => {
                  const w = Number(e.target.value) / 2;
                  onChange({ ...t, hull_min: [-w, -w, t.hull_min[2]], hull_max: [w, w, t.hull_max[2]] });
                }} />
              </label>
              <label className="cs-inline">
                {tx("height")}
                <input className="search cs-numbox" type="number" min={30} max={256} value={height} aria-label={tx("height")} onChange={(e) => onChange({ ...t, hull_min: [t.hull_min[0], t.hull_min[1], 0], hull_max: [t.hull_max[0], t.hull_max[1], Number(e.target.value)] })} />
              </label>
            </span>
          </Field>
          <Field name={tx("fly.headDamage")} note={t.head_damage > 0 ? tx("fly.headDamageTimes") : tx("fly.headDamageOwn")} problems={p("head_damage")}>
            {n("head_damage", tx("fly.headDamage"), { step: 0.5, unit: "×" })}
          </Field>
          <Field name={tx("skin")} note={tx("modelsMoreOne")} problems={p("skin")}>
            {n("skin", tx("skin"), { sliderMax: 8 })}
          </Field>
          <Field name={tx("body")} note={tx("modelsPartsChoose")} problems={p("body")}>
            {n("body", tx("body"), { sliderMax: 8 })}
          </Field>
          <Field name={tx("standTint")} note={tx("standPlaysTellTypes")} problems={p("fallback_glow")}>
            <span className="cs-inline">
              <Switch on={!isOff(t.fallback_glow)} onChange={(on) => set("fallback_glow", on ? [40, 140, 20] : [0, 0, 0])} label={tx("tinted")} />
              {!isOff(t.fallback_glow) && <input type="color" value={hex(t.fallback_glow)} aria-label={tx("standTintColor")} onChange={(e) => set("fallback_glow", rgb(e.target.value))} />}
            </span>
          </Field>
          <Field name={tx("allModelCandidates")} note={tx("spaceSeparatedFirstOne")} problems={[]}>
            <input className="search cs-wide" value={t.model} aria-label={tx("allModelCandidates")} spellCheck={false} onChange={(e) => set("model", e.target.value)} />
          </Field>
        </>
      ))}
    </div>
  );
}
