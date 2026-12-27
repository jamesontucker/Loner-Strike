// What's picked in the map: an entity's class and keys (target/targetname links go to the
// other end), or a surface's texture. With nothing picked, a searchable list of entities.

import { useMemo, useState } from "react";
import { copyText } from "../../../api";
import { useTools } from "../../../stores/tools";
import { useToast } from "../../../ui";
import type { MapEntity } from "../toolsApi";
import { fmtVec, type Vec3 } from "../viewer/coords";
import { entityCentre } from "../viewer/Entities";
import type { ModelMesh } from "../viewer/World";
import type { Overlays } from "../MapViewer";
import { AreaPanel, BotPanel, JumpPanel } from "./OverlayPanels";
import { matches, searchWords } from "../common/search";
import { tr, Trans, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "panels");

/** Keys whose value names another entity's targetname. */
const LINK_KEYS = new Set(["target", "killtarget", "master", "netname"]);

/** "In this map": what each class is, in words (the classname stays beside it, small). */
const CLASS_WORDS = (): Record<string, string> => ({
  info_player_start: tx("ctSpawns"),
  info_player_deathmatch: tx("tSpawns"),
  info_vip_start: tx("vipStart"),
  func_bomb_target: tx("bombSites"),
  info_bomb_target: tx("bombSitesPoints"),
  func_buyzone: tx("buyZones"),
  func_hostage_rescue: tx("hostageRescueZones"),
  info_hostage_rescue: tx("hostageRescuePoints"),
  hostage_entity: tx("hostages"),
  func_vip_safetyzone: tx("vipEscapeZones"),
  func_escapezone: tx("escapeZones"),
  armoury_entity: tx("weaponsFloor"),
  game_player_equip: tx("startingGear"),
  info_map_parameters: tx("mapRules"),
  func_breakable: tx("breakables"),
  func_pushable: tx("pushables"),
  func_door: tx("doors"),
  func_door_rotating: tx("rotatingDoors"),
  func_button: tx("buttons"),
  func_rot_button: tx("rotatingButtons"),
  func_wall: tx("solidWallsEntities"),
  func_wall_toggle: tx("wallsTurnOff"),
  func_illusionary: tx("notSolid"),
  func_water: tx("water"),
  func_ladder: tx("ladders"),
  func_rotating: tx("spinningParts"),
  func_train: tx("movingTrains"),
  func_tracktrain: tx("drivableTrains"),
  func_conveyor: tx("conveyors"),
  func_plat: tx("lifts"),
  func_mortar_field: tx("mortarFields"),
  func_friction: tx("slipperyAreas"),
  light: tx("lights"),
  light_spot: tx("spotlights"),
  light_environment: tx("sun"),
  ambient_generic: tx("sounds"),
  env_sound: tx("echoZones"),
  env_sprite: tx("sprites"),
  env_glow: tx("glows"),
  env_beam: tx("beams"),
  env_laser: tx("lasers"),
  env_spark: tx("sparks"),
  env_shake: tx("screenShakes"),
  env_fade: tx("screenFades"),
  env_explosion: tx("explosions"),
  env_render: tx("lookChangers"),
  env_fog: tx("fog"),
  cycler_sprite: tx("models"),
  cycler: tx("models"),
  info_target: tx("targetPoints"),
  info_null: tx("spotMarkers"),
  info_teleport_destination: tx("teleportExits"),
  info_intermission: tx("endMapCameras"),
  path_corner: tx("pathPoints"),
  path_track: tx("trackPoints"),
  trigger_multiple: tx("triggers"),
  trigger_once: tx("oneTimeTriggers"),
  trigger_hurt: tx("hurtZones"),
  trigger_push: tx("pushZones"),
  trigger_teleport: tx("teleports"),
  trigger_gravity: tx("gravityZones"),
  trigger_camera: tx("cameras"),
  trigger_relay: tx("relays"),
  trigger_changetarget: tx("targetChangers"),
  trigger_auto: tx("startMapTriggers"),
  multi_manager: tx("eventTimers"),
  multisource: tx("locksAll"),
  game_text: tx("screenMessages"),
  game_end: tx("mapEnders"),
  game_score: tx("scoreGivers"),
  weaponbox: tx("droppedWeapons"),
});
const classWords = (cls: string) => CLASS_WORDS()[cls] ?? cls;

const nameOf = (e: MapEntity) => e.keys.targetname || (e.origin ? fmtVec(e.origin) : e.model ?? `#${e.index}`);

export function Inspector({ entities, meshes, overlays }: { entities: MapEntity[]; meshes: ModelMesh[]; overlays: Overlays }) {
  const sel = useTools((s) => s.selection);
  const { select, look } = useTools.getState();
  const toast = useToast();
  const byName = useMemo(() => {
    const m = new Map<string, MapEntity[]>();
    for (const e of entities) if (e.keys.targetname) m.set(e.keys.targetname, [...(m.get(e.keys.targetname) ?? []), e]);
    return m;
  }, [entities]);

  const copy = async (what: "point" | "origin" | "center", v: Vec3) => toast((await copyText(fmtVec(v))) ? tx(`copied.${what}`, { xyz: fmtVec(v) }) : tx("couldntCopy"), false);
  const goTo = (e: MapEntity) => {
    select({ kind: "entity", index: e.index });
    const c = entityCentre(e, meshes);
    if (c) look(c.point, c.size);
  };

  if (sel?.kind === "area" && overlays.nav) return <AreaPanel nav={overlays.nav} know={overlays.know} index={sel.index} />;
  if (sel?.kind === "jump" && overlays.jumps?.links[sel.index]) return <JumpPanel jumps={overlays.jumps} nav={overlays.nav} index={sel.index} />;
  if (sel?.kind === "bot" && overlays.replay) return <BotPanel replay={overlays.replay} trace={overlays.trace} id={sel.id} />;

  if (sel?.kind === "face") {
    const brush = sel.model ? meshes.find((m) => m.model === sel.model)?.entity : null;
    return (
      <section className="tools-panel" aria-label={tx("picked")}>
        <h3>{tx("surface")}</h3>
        <dl className="tools-keys">
          <dt>{tx("texture")}</dt>
          <dd className="mono">{sel.texture}</dd>
          <dt>{tx("part")}</dt>
          <dd>{brush ? <button type="button" className="link inline" onClick={() => goTo(brush)}>{brush.classname}</button> : tx("world")}</dd>
          <dt>{tx("point")}</dt>
          <dd className="mono">{fmtVec(sel.point)}</dd>
        </dl>
        <div className="row">
          <button className="btn small" onClick={() => copy("point", sel.point)}>{tx("copyPoint")}</button>
          <button className="btn small" onClick={() => select(null)}>{tx("clear")}</button>
        </div>
      </section>
    );
  }

  const ent = sel?.kind === "entity" ? entities.find((e) => e.index === sel.index) : null;
  if (!ent) return <EntityList entities={entities} onPick={goTo} />;

  const centre = entityCentre(ent, meshes);
  const usedBy = ent.keys.targetname ? entities.filter((o) => o !== ent && Object.entries(o.keys).some(([k, v]) => LINK_KEYS.has(k) && v === ent.keys.targetname)) : [];
  const keys = Object.entries(ent.keys).filter(([k]) => k !== "classname");
  return (
    <section className="tools-panel" aria-label={tx("picked")}>
      <h3 className="tools-class">{ent.classname || tx("noClass")}</h3>
      {ent.keys.targetname && <p className="small-note muted"><Trans t={tx} k="named" vars={{ targetname: ent.keys.targetname }} /></p>}
      <div className="row">
        {centre && <button className="btn small" onClick={() => look(centre.point, centre.size)}>{tx("look")}</button>}
        {centre && <button className="btn small" onClick={() => copy(ent.origin ? "origin" : "center", ent.origin ?? centre.point)}>{ent.origin ? tx("copyOrigin") : tx("copyCenter")}</button>}
        <button className="btn small" onClick={() => select(null)}>{tx("clear")}</button>
      </div>
      {keys.length > 0 && (
        <dl className="tools-keys">
          {keys.map(([k, v]) => {
            const to = LINK_KEYS.has(k) ? byName.get(v) : undefined;
            return (
              <div key={k} className="tools-key">
                <dt>{k}</dt>
                <dd className="mono">
                  {to?.length ? (
                    <button type="button" className="link inline" title={tx("go", { classname: to[0].classname })} onClick={() => goTo(to[0])}>{v}</button>
                  ) : (
                    v
                  )}
                  {to && to.length > 1 && <span className="muted"> {" "}<Trans t={tx} k="more" vars={{ count: to.length - 1 }} /></span>}
                </dd>
              </div>
            );
          })}
        </dl>
      )}
      {usedBy.length > 0 && (
        <>
          <h4>{tx("setOff")}</h4>
          <ul className="tools-links">
            {usedBy.map((o) => (
              <li key={o.index}>
                <button type="button" className="link inline" onClick={() => goTo(o)}>{o.classname}</button> <span className="muted mono">{nameOf(o)}</span>
              </li>
            ))}
          </ul>
        </>
      )}
    </section>
  );
}

/** Every entity, grouped by class, with a search. */
function EntityList({ entities, onPick }: { entities: MapEntity[]; onPick: (e: MapEntity) => void }) {
  const [q, setQ] = useState("");
  const groups = useMemo(() => {
    const w = searchWords(q);
    const m = new Map<string, MapEntity[]>();
    for (const e of entities) {
      if (e.classname === "worldspawn") continue;
      // class, its names and links, the model, and any key's value ("bombtarget", "hostage")
      if (w.length && !matches(w, e.classname, classWords(e.classname), e.model, ...Object.values(e.keys))) continue;
      m.set(e.classname, [...(m.get(e.classname) ?? []), e]);
    }
    // the ones with words first, by those words; then the rest by classname
    return [...m.entries()].sort((a, b) => Number(!(a[0] in CLASS_WORDS())) - Number(!(b[0] in CLASS_WORDS())) || classWords(a[0]).localeCompare(classWords(b[0])));
  }, [entities, q]);
  return (
    <section className="tools-panel" aria-label={tx("entities")}>
      <h3>{tx("map")}</h3>
      <p className="small-note muted">{tx("clickSomethingViewSee")}</p>
      <input className="search" type="search" aria-label={tx("findEntities")} placeholder={tx("findLikeSpawnDoor")} value={q} onChange={(e) => setQ(e.target.value)} />
      <div className="tools-groups">
        {groups.map(([cls, list]) => (
          <details key={cls} open={!!q.trim() && groups.length <= 3}>
            <summary>
              {cls in CLASS_WORDS() ? (
                <>
                  {classWords(cls)} <span className="muted">({list.length})</span> <span className="tools-cls mono">{cls}</span>
                </>
              ) : (
                <>
                  <span className="mono">{cls}</span> <span className="muted">({list.length})</span>
                </>
              )}
            </summary>
            <ul className="tools-links">
              {list.slice(0, 200).map((e) => (
                <li key={e.index}>
                  <button type="button" className="link inline" onClick={() => onPick(e)}>{nameOf(e)}</button>
                </li>
              ))}
              {list.length > 200 && <li className="muted">{tx("andMore", { count: list.length - 200 })}</li>}
            </ul>
          </details>
        ))}
        {!groups.length && <p className="small-note muted">{entities.length ? tx("nothingMatches") : tx("noEntitiesMap")}</p>}
      </div>
    </section>
  );
}
