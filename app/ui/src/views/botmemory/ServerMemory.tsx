// A hosted server's bots remembering its players (botmemory.rs, by Steam ID): its own switch and
// Clear, in the server's AI & voice tab. (Your own game's are on Bots › Memory.)
import { useActions } from "../../api";
import { useT } from "../../i18n";
import { BusyButton, SectionHead, Switch, useConfirm, useToast } from "../../ui";
import { useBotMemory, useMemoryPost } from "./api";
import "./botmemory.css";

export function ServerMemory({ server, name }: { server: string; name: string }) {
  const { t } = useT("botmemory");
  const q = useBotMemory();
  const ask = useConfirm();
  const toast = useToast();
  const post = useMemoryPost();
  const { run, busy } = useActions();
  const s = q.data?.servers?.find((x) => x.id === server);
  if (!s) return null;
  const sk = `botmemory:switch:${server}`;
  const ck = `botmemory:clear-server:${server}`;
  const flip = (v: boolean) =>
    run(sk, async () => {
      const r = await post("switch", { on: v, server });
      if (r.ok === false) return toast(r.error ?? t("unreachable"), true);
      toast(t(r.how === "live" ? "servers.changedLive" : "servers.changedNext", { name }));
    }, t("saving"));
  const clear = async () => {
    if (!(await ask(t("servers.clearAsk", { name }), { ok: t("servers.clearOk"), danger: true }))) return;
    await run(ck, async () => {
      const r = await post("clear", { server });
      if (r.ok === false) return toast(r.error ?? t("unreachable"), true);
      toast(t("servers.cleared", { name }));
    }, t("clearing"));
  };
  return (
    <section className="bm-server-box" aria-label={t("servers.title")}>
      <SectionHead docs="bot-memory" title={t("servers.title")} />
      <div className="panel settings-list">
        <div className="row between setting-line toggle">
          <div>
            <b>{t("servers.switchTitle")}</b>
            <p className="muted">{t("servers.note")}</p>
            {busy(sk) && (
              <p className="muted bm-saving">
                <span className="spinner" aria-hidden="true" />
                {t("saving")}
              </p>
            )}
          </div>
          <Switch on={s.on !== false} label={t("servers.switchLabel", { name })} disabled={busy(sk)} onChange={flip} />
        </div>
        <div className="row between setting-line">
          <div>
            <b>{t("servers.clearTitle")}</b>
            <p className="muted">{t("servers.clearNote")}</p>
          </div>
          <BusyButton className="btn danger" busy={busy(ck)} label={t("servers.clear")} busyLabel={t("clearing")} onClick={clear} />
        </div>
      </div>
    </section>
  );
}
