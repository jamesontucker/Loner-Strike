// The weapon's picture in the game's weapon list (what you see when switching weapons). The game
// draws 170 x 45 pixels from a sprite's top left corner, twice (plain and picked), on every screen
// size: sprites/weapon_lsw_<name>.txt, which the app writes (weapons.rs hud_txt). Without one it's the
// icon of the gun it's built on, from the game's own sheets.

import { useQuery } from "@tanstack/react-query";
import { FilePick } from "../common/FilePick";
import { spriteInfo, spriteUrl } from "../editor/contentApi";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "weapons");

const W = 170, H = 45;
/** the game's own (cstrike/sprites/weapon_<gun>.txt, weapon_s at 640): the sheet and how far down */
const ICON: Record<string, [string, number]> = {
  ak47: ["640hud11", 0], m4a1: ["640hud5", 45], galil: ["640hud18", 45], famas: ["640hud18", 90], aug: ["640hud15", 45], sg552: ["640hud11", 45], mp5navy: ["640hud4", 180], p90: ["640hud13", 0], ump45: ["640hud5", 90], mac10: ["640hud15", 0], tmp: ["640hud5", 0], m249: ["640hud6", 0],
  m3: ["640hud4", 135], xm1014: ["640hud13", 135], awp: ["640hud5", 135], scout: ["640hud13", 45], g3sg1: ["640hud5", 180], sg550: ["640hud15", 180], deagle: ["640hud11", 90], usp: ["640hud4", 90], glock18: ["640hud4", 45], p228: ["640hud13", 90], fiveseven: ["640hud15", 135], elite: ["640hud15", 90],
};
const FOLDERS = ["cstrike", "cstrike_downloads", "czero", "valve"];

export function WeaponIcon({ value, base, baseLabel, name, onChange }: { value: string; base: string; baseLabel: string; name: string; onChange: (v: string) => void }) {
  // the sprite's size and where it is
  const info = useQuery({
    queryKey: ["tools", "weapons", "icon", value],
    enabled: !!value.trim(),
    staleTime: 30_000,
    retry: false,
    queryFn: async () => {
      for (const folder of FOLDERS) {
        const r = await spriteInfo({ folder, path: value }).catch(() => null);
        if (r && !r.error && r.frames) return { folder, width: r.width, height: r.height };
      }
      return null;
    },
  });
  const [sheet, y] = ICON[base] ?? ICON.ak47;
  const url = value ? info.data && spriteUrl({ folder: info.data.folder, path: value }) : spriteUrl({ folder: "cstrike", path: `sprites/${sheet}.spr` });
  const small = info.data && (info.data.width < W || info.data.height < H);
  return (
    <div className="wi">
      <div className="wi-mock" role="img" aria-label={tx("icon.mock", { name })}>
        <div className="wi-slots" aria-hidden="true">
          {[1, 2, 3, 4, 5].map((n) => (
            <i key={n} className={n === 1 ? "on" : ""}>
              {n}
            </i>
          ))}
        </div>
        <div className="wi-icon" style={url ? { backgroundImage: `url("${url}")`, backgroundPosition: value ? "0 0" : `0 -${y}px` } : undefined}>
          {!url && <span>{name}</span>}
        </div>
      </div>
      <FilePick kind="sprite" value={value} label={tx("key.hud")} empty={tx("hudBase", { base: baseLabel })} spriteSize={[176, 48]} onChange={onChange} />
      {value && !info.isPending && !info.data && <p className="cs-warning">{tx("icon.missing")}</p>}
      {small && <p className="cs-warning">{tx("icon.small", { w: info.data!.width, h: info.data!.height })}</p>}
    </div>
  );
}
