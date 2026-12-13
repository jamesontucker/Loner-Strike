// Memory on or off for your own game (botmemory.rs POST /switch): on the What bots remember page and
// Settings › Privacy
import { useActions } from "../../api";
import { useT } from "../../i18n";
import { Switch, useToast } from "../../ui";
import { useMemoryPost } from "./api";
import "./botmemory.css";

/** Memory on or off for your own game (Play), with what it does; also on Settings › Privacy */
export function MemorySwitch({ on, game }: { on: boolean; game: boolean }) {
  const { t } = useT("botmemory");
  const toast = useToast();
  const post = useMemoryPost();
  const { run, busy } = useActions();
  const key = "botmemory:switch:local";
  const flip = (v: boolean) =>
    run(key, async () => {
      const r = await post("switch", { on: v });
      if (r.ok === false) return toast(r.error ?? t("unreachable"), true);
      toast(t(v ? "switch.turnedOn" : "switch.turnedOff"));
    }, t("saving"));
  return (
    <div className="row between setting-line toggle bm-switch">
      <div>
        <b>{t("switch.title")}</b>
        <p className="muted">{t("switch.note")}</p>
        {busy(key) && (
          <p className="muted bm-saving">
            <span className="spinner" aria-hidden="true" />
            {t("saving")}
          </p>
        )}
      </div>
      <Switch on={on} label={t("switch.title")} disabled={!game || busy(key)} onChange={flip} />
    </div>
  );
}
