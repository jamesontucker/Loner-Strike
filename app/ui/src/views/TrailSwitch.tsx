// The plan trail's switch (gm_trail, gm_trail.sma): the same setting as the Bots page's "Plan trail" row,
// for Career's Your role and the overlay's bar. With a game running it's changed in that game (gm_set,
// kept like any setting), else in the next game's settings. A /trail in the game after it still counts
// for that player (the plugin keeps the newer of the two).
import { useEffect, useState } from "react";
import { cmd, getJson, postJson, useActions } from "../api";
import { serverText, useT } from "../i18n";
import { useGameState } from "../queries";
import { Info, Segmented, useToast } from "../ui";

type Row = { cvar: string; value: string };

export function TrailSwitch({ compact }: { compact?: boolean }) {
  const { t } = useT("bots");
  const toast = useToast();
  const { run, busy } = useActions();
  const { state, refresh } = useGameState();
  const liveRow = state?.online ? (state as { settings?: Row[] }).settings?.find((s) => s.cvar === "gm_trail") : undefined;
  const [saved, setSaved] = useState<string | null>(null);
  const [mine, setMine] = useState<string | null>(null);
  useEffect(() => {
    if (liveRow || compact) return;
    let gone = false;
    getJson<{ settings?: Row[] }>("/api/app/saved-settings")
      .then((d) => !gone && setSaved(d.settings?.find((s) => s.cvar === "gm_trail")?.value ?? "1"))
      .catch(() => !gone && setSaved("1"));
    return () => {
      gone = true;
    };
  }, [!!liveRow, compact]);
  // (the overlay shows it only over a game with the plugin)
  if (compact && !liveRow) return null;
  const value = mine ?? liveRow?.value ?? saved;
  if (value == null) return null;
  const key = "trail:switch";
  const set = (v: string) =>
    run(
      key,
      async () => {
        try {
          if (liveRow) await cmd("gm_set", ["gm_trail", v]);
          else {
            // (a save that failed says so, and the switch stays as it was: R-066)
            const r = await postJson<{ ok?: boolean; error?: string }>("/api/app/saved-settings", { cvar: "gm_trail", value: v });
            if (r?.error) return toast(serverText(r), true);
          }
          setMine(v);
          setTimeout(() => {
            setMine(null);
            refresh();
          }, 2500);
          if (!liveRow) setSaved(v);
        } catch (e) {
          toast((e as Error).message, true);
        }
      },
      t("trail.saving"),
    );
  return (
    <div className={compact ? "trail-switch compact" : "trail-switch"}>
      <span className="name">
        {t("trail.name")}
        {!compact && <Info text={t("trail.info")} />}
      </span>
      <Segmented label={t("trail.name")} values="0 1" labels={[t("trail.off"), t("trail.on")]} current={value === "0" ? "0" : "1"} disabled={busy(key)} onPick={(v) => v !== value && set(v)} />
      {busy(key) && (
        <span className="muted" role="status">
          <span className="spinner" aria-hidden="true" /> {t("trail.saving")}
        </span>
      )}
    </div>
  );
}
