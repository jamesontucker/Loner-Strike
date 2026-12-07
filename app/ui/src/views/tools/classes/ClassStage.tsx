// The class, big and always on screen: its player model in the 3D test range (range/). Each tab
// shows its own side of it: the look by itself, its speed and jump beside a normal player, the gun
// it starts with, its abilities played, and the menu players pick it from.

import { useQuery } from "@tanstack/react-query";
import { forwardRef, lazy, Suspense, useImperativeHandle, useMemo, useRef, useState } from "react";
import { Segmented } from "../../../ui";
import { errorText } from "../common/api";
import { customName } from "../common/WeaponPicker";
import { PreviewBoundary } from "../common/StudioKit";
import { classEdit } from "../range/edited";
import { useEditPlay } from "../range/useEditPlay";
import { STOCK } from "../weapons/stock";
import { isItem, weaponStatus } from "../weapons/weaponsApi";
import type { Paths } from "../range/RangeView";
import type { Act, Setup } from "../range/sim";
import { modelCheck, modelPath, STOCK_CT, STOCK_T, type Class } from "./classesApi";
import { Problems } from "./parts";
import type { TabId } from "./tabs";
import { serverText, tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "classes");

const Range = lazy(() => import("./ClassRangeView"));
const Plain = lazy(() => import("./ClassPreview"));

/** (a number being typed may be empty or out of range) */
const within = (v: number, lo: number, hi: number, none: number) => (Number.isFinite(v) ? Math.min(hi, Math.max(lo, v)) : none);

type Team = "any" | "t" | "ct";

/** The model the game puts on a player of this class for a team (its own, else the team's stock). */
export function shownModel(c: Class, team: Team): { name: string; stock: boolean } {
  const own = team === "t" ? c.model_t || c.model : team === "ct" ? c.model_ct || c.model : c.model;
  if (own) return { name: own, stock: false };
  return { name: team === "ct" ? STOCK_CT : STOCK_T, stock: true };
}
/** Which team's look stands for the class (its card, its preview). */
export const ownTeam = (c: Class): Team => (c.team === "ct" || c.team === "t" ? c.team : "any");

/** What's wrong with the player model, if anything: hit groups (errors), animations (notes). */
function ModelChecks({ name }: { name: string }) {
  const q = useQuery({ queryKey: ["tools", "classes", "model-check", name], queryFn: () => modelCheck(name), staleTime: 30_000, retry: false });
  if (q.isPending) return null;
  const r = q.data as (typeof q.data & { error?: string }) | undefined;
  const bad = q.isError ? errorText(q.error, tx("couldntCheckModel")) : r?.error ? serverText(r) : "";
  if (bad) return <p className="cs-error cl-check">{bad}</p>;
  if (!r?.problems.length) return null;
  return (
    <div className="cl-check" data-testid="cl-model-check">
      <Problems list={[...r.problems].sort((a, b) => Number(b.error) - Number(a.error))} />
    </div>
  );
}

export type StageHandle = { play: (a: Act) => void };

/** One row of the pick menu as the game draws it. */
export type MenuRow = { name: string; desc: string; line: string; me: boolean };

export const ClassStage = forwardRef<StageHandle, { c: Class; tab: TabId; /** said in the picture on Weapons */ caption: string; /** the pick menu (Where it's used) */ menu: { title: string; rows: MenuRow[]; /** nobody picks there */ given?: boolean } | null; /** the 3D view can't be drawn: abilities can't be played */ onFlat: () => void }>(function ClassStage({ c, tab, caption, menu, onFlat }, ref) {
  const [team, setTeam] = useState<Team>("any");
  const [flat, setFlat] = useState(false);
  const range = useRef<{ act: (a: Act, by?: "edit") => void } | null>(null);
  const perTeam = !!(c.model_t || c.model_ct);
  const model = shownModel(c, perTeam ? team : ownTeam(c));
  const path = modelPath(model.name);
  const alone = tab !== "stats";
  const setup: Setup = useMemo(
    () => ({
      w: null, all: [], dist: 420, stance: "still", aim: "target", seed: 7, alone,
      cls: { speed: within(c.speed, 0.3, 2, 1), jump: within(c.jump, 0.5, 3, 1), gravity: within(c.gravity, 0.1, 3, 1), knockback: within(c.knockback, 0, 5, 1), health: within(c.health, 1, 10000, 100), armor: within(c.armor, 0, 255, 0), helmet: c.helmet >= 1,
        // (on the other tabs nothing is played: nobody to heal, no one hurt)
        abilities: tab === "abilities" ? c.abilities.map((a) => ({ behaviors: a.behaviors, fx: a.fx, key: a.key, cd: a.cd || 0, snd: a.snd })) : [], triggers: tab === "abilities" ? c.triggers : {} },
    }),
    [c, alone, tab],
  );
  // the last gun it was given, in its hands (your own: its model, or the gun it's made from)
  const guns = c.weapons.split(/\s+/).filter((w) => customName(w) || STOCK.some((s) => s.id === w));
  const held = tab === "weapons" ? guns[guns.length - 1] : undefined;
  const own = held ? customName(held) : null;
  const yours = useQuery({ queryKey: ["tools", "weapons"], queryFn: ({ signal }) => weaponStatus(signal), enabled: !!own, staleTime: 30_000, retry: false });
  const mine = own ? [...(yours.data?.weapons ?? []), ...(yours.data?.installed ?? [])].find((w) => w.name === own) : undefined;
  const pModel = (w: string) => `models/p_${w === "mp5navy" ? "mp5" : w}.mdl`;
  const gun = !held ? undefined : !own ? pModel(held) : !mine || isItem(mine) ? undefined : mine.model_p.trim() || (mine.picked?.base ? pModel(mine.picked.base) : undefined);
  const paths: Paths = useMemo(() => ({ me: path, stock: /\/gign\.mdl$/.test(path) ? undefined : "models/player/gign/gign.mdl", target: "models/player/leet/leet.mdl", gun, projs: [] }), [path, gun]);
  useImperativeHandle(ref, () => ({ play: (a) => range.current?.act(a) }));
  // an edit is played back, on the tab that shows it
  const edited = useEditPlay(c, (was, now) => {
    const a = classEdit(was, now);
    return a && (/^(ability|trigger)/.test(a) ? tab === "abilities" : tab === "stats") ? a : null;
  }, (a) => range.current?.act(a, "edit"));
  const wait = (
    <p className="muted cl-wait">
      <span className="spinner" aria-hidden="true" /> {tx("loading3d")}
    </p>
  );
  return (
    <section className="cl-stage" aria-label={tx("preview")} data-testid="cl-stage">
      <div className={`cl-view${edited ? " edited" : ""}`}>
        <PreviewBoundary reset={`${path}|${c.name}|${JSON.stringify(setup.cls)}`}>
        <Suspense fallback={wait}>
          {flat ? (
            <Plain path={path} />
          ) : (
            <Range
              ref={range}
              setup={setup}
              paths={paths}
              label={tx(alone ? "stageAlone" : "stageBeside", { name: c.display || c.name })}
              caption={tab === "stats" ? tx("besideNormal") : tab === "look" ? tx("dragIt") : tab === "weapons" ? caption : tab === "abilities" && c.abilities.some((a) => a.behaviors.trim()) ? tx("pressPlay") : ""}
              moves={tab === "stats" ? "run" : tab === "abilities" ? "replay" : ""}
              onFail={() => {
                setFlat(true);
                onFlat();
              }}
            />
          )}
        </Suspense>
        </PreviewBoundary>
        {tab === "look" && perTeam && (
          <div className="cl-stage-top">
            <Segmented label={tx("teamLabel")} values="t ct" labels={[tx("teamView.t"), tx("teamView.ct")].join("|")} current={team === "ct" ? "ct" : "t"} onPick={(v) => setTeam(v as Team)} />
          </div>
        )}
        {tab === "where" && menu && (
          <div className="cl-menu" role="img" aria-label={menu.given ? menu.title : tx("menuAria", { list: menu.rows.map((r) => r.name).join(", ") })}>
            {!menu.given && <p className="cl-menu-title">{tx("menuTitle")}</p>}
            <ol hidden={menu.given}>
              {menu.rows.slice(0, 5).map((r, i) => (
                <li key={i} className={r.me ? "me" : undefined}>
                  <b>{i + 1}.</b> {r.name} {r.desc && <i>- {r.desc}</i>}
                  <span>{r.line}</span>
                </li>
              ))}
            </ol>
            <p className="cl-menu-cap">{menu.title}</p>
          </div>
        )}
      </div>
      {tab === "look" && !model.stock && <ModelChecks name={model.name} />}
    </section>
  );
});
