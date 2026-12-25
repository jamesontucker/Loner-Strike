// Which maps suit a mode by their names, for modes without their own map list (Play's map pickers,
// the mode switch, and a server's missing maps for a mode: MapCopy.tsx ModeMapsMissing).
import type { MapInfo } from "./types";

// Map names that suit a mode, for modes without their own map list
export const MODE_PREFIX: Record<string, string[]> = {
  zombie: ["zm_", "zp_", "ze_"], zp5: ["zm_", "zp_", "ze_"], ze: ["ze_"], hns: ["hns_", "hnsbr_", "hnscn_", "hnsru_", "hnsbg_", "hide_", "hide"], hns_chase: ["hns_", "hnsbr_", "hnscn_", "hnsru_", "hnsbg_", "hide_", "hide"], deathrun: ["deathrun_", "dr_"], deathrace: ["deathrace_"], fun: ["fun_", "crazy", "supercrazy", "megacrazy"], race: ["race_", "kart_", "ka_kart", "he_kart"], jailbreak: ["jail_", "jb_"],
  br: ["br_", "de_aztec", "cs_italy", "de_dust2", "de_inferno", "de_train"],
  laststand: ["ls_", "de_dust2", "de_inferno", "de_nuke", "de_aztec", "cs_office"],
  kreedz: ["kz_", "bkz_", "xc_", "kzm_"], surf: ["surf_"], soccerjam: ["soccerjam", "sj_"], basebuilder: ["bb_", "basebuilder"],
  paintball: ["pb_", "paintball", "cspaintball"], knife: ["ka_", "knife", "35hp"], grenadewar: ["he_"], awp: ["awp_"], scoutz: ["scoutz", "scout"],
  pistols: ["aim_", "fy_", "pistol"], deagle: ["aim_", "fy_", "deagle"], classic: ["de_", "cs_", "as_"], war3: ["de_", "cs_"], shero: ["de_", "cs_"],
};

/** A whole stock map's name in MODE_PREFIX (not a prefix like "de_"): a map a mode also plays on */
export const STOCK_NAME = /^(de|cs|as)_./;

/** Does a map suit the mode by its name? For Zombie Escape also the escape maps from before
 *  ze_, named zm_ (the app finds them: zm_escape.rs), unless the player turned them off. */
export function fitsMode(mode: string | undefined, m: MapInfo, zm: boolean): boolean {
  const n = m.name.toLowerCase();
  if ((MODE_PREFIX[mode ?? ""] ?? []).some((p) => n.startsWith(p))) return true;
  return mode === "ze" && zm && !!m.zmEscape;
}

