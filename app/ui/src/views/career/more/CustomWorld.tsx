// New career: the Living world preset and the Custom world switch (mockup v6 18). The form sends
// `world` and `custom_world` with the new-career request (career/mod.rs NewReq); a Custom world
// can't be Hardcore (NewCareer disables it, the server refuses it too).
import { useT } from "../../../i18n";
import "./people.css";

const PRESETS = ["focused", "standard", "full"];

export default function CustomWorld({ world, setWorld, custom, setCustom, busy }: { world: string; setWorld: (w: string) => void; custom: boolean; setCustom: (on: boolean) => void; busy?: boolean }) {
  const { t } = useT("career");
  return (
    <div className="mp-nc" data-custom-world>
      <h3>{t("morePeople.nc.living")}</h3>
      <div className="mp-preset" role="radiogroup" aria-label={t("morePeople.nc.living")}>
        {PRESETS.map((p) => (
          <button key={p} type="button" role="radio" aria-checked={world === p} disabled={busy} onClick={() => setWorld(p)} data-world={p}>
            <b>{t(`morePeople.world.presets.${p}.name`)}</b>
            <span>{t(`morePeople.nc.presets.${p}`)}</span>
          </button>
        ))}
      </div>
      <p className="rooms-small rooms-dim rooms-note">{t("morePeople.nc.livingNote")}</p>
      <button type="button" role="switch" className="mp-tog" aria-checked={custom} disabled={busy} onClick={() => setCustom(!custom)} data-custom-toggle>
        <span className="swi" aria-hidden="true" />
        <span>
          <b>{t("morePeople.nc.custom")} <span className="mp-badge">{t("morePeople.nc.badge")}</span></b>
          <p>{t("morePeople.nc.customText")}</p>
        </span>
      </button>
      {custom && (
        <>
          <h3>{t("morePeople.nc.withCustom")}</h3>
          <ul className="mp-lst" style={{ marginTop: 8 }}>
            <li>{t("morePeople.nc.c1")}</li>
            <li>{t("morePeople.nc.c2")}</li>
            <li>{t("morePeople.nc.c3")}</li>
            <li className="x">{t("morePeople.nc.c4")}</li>
            <li>{t("morePeople.nc.c5")}</li>
          </ul>
        </>
      )}
    </div>
  );
}
