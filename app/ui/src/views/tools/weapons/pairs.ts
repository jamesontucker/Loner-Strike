// Settings where one overrides or delays another, said under the one that's affected, with its numbers
// (gm_customweapons proj_think and ham_secondary: what happens first).

import { num } from "./projPath";
import { parseBehaviors } from "../range/rules";
import { more, type Weapon } from "./weaponsApi";

/** A note's key (weapons:pair.*) and numbers, or null when the setting does just what it says. */
export function pairNote(w: Weapon, key: string): { k: string; vars?: Record<string, number> } | null {
  const n = (k: string, d = 0) => num(w, k, d);
  const bounces = n("proj_bounces"), fuse = n("proj_fuse"), life = n("proj_life", 8), sticky = more(w, "proj_sticky") || "none", remote = more(w, "proj_remote") === "1", mine = n("proj_mine");
  const sticksWorld = sticky === "world" || sticky === "both";
  const alt = parseBehaviors(more(w, "on_secondary")).length > 0;
  switch (key) {
    case "proj_sticky":
      if (sticksWorld && bounces > 0) return { k: "bounceStick", vars: { count: Math.round(bounces) } };
      return sticky === "players" && n("proj_pierce") > 0 ? { k: "pierceStick" } : null;
    case "proj_bounces":
      if (bounces <= 0) return null;
      if (sticksWorld) return { k: "bounceStick", vars: { count: Math.round(bounces) } };
      return remote || mine > 0 ? null : { k: fuse > 0 ? "bounceFuse" : "bounceEnd" };
    case "proj_fuse":
      if (fuse <= 0) return null;
      if (life < fuse) return { k: "lifeFuse", vars: { n: life } };
      return bounces > 0 || sticksWorld || remote || mine > 0 ? { k: "fusePlayer" } : { k: "fuseHit" };
    case "proj_return":
      return n("proj_return") > 0 && life < n("proj_return") ? { k: "lifeReturn", vars: { n: life } } : null;
    case "proj_remote":
      return !remote ? null : alt ? { k: "remoteAlt" } : w.zoom > 0 ? { k: "remoteZoom" } : null;
    case "proj_mine":
      return mine > 0 && fuse > 0 ? { k: "mineFuse", vars: { n: fuse } } : null;
    case "proj_pierce":
      return n("proj_pierce") > 0 && (sticky === "players" || sticky === "both") ? { k: "pierceStick" } : null;
    case "proj_arm":
      return n("proj_arm") > 0 ? { k: "armBounce" } : null;
    case "proj_orbit":
      return n("proj_orbit") > 0 ? { k: "orbitAll" } : null;
    case "proj_split_on":
      return more(w, "proj_split") && fuse > 0 && !["bounce", "timer"].includes(more(w, "proj_split_on")) ? { k: "splitFuse" } : null;
    case "cone_area":
      return n("cone_area") > 0 ? { k: "coneAll" } : null;
    case "beam_heal":
      return n("beam_heal") > 0 ? { k: "healAll" } : null;
    case "zoom":
      return w.zoom <= 0 ? null : alt ? { k: "altZoom" } : remote ? { k: "remoteZoom" } : null;
  }
  return null;
}
