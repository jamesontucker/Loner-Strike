// The player's own game with another bot brain or a bot pack's files in it (app_api's
// game.foreign_bots, setup/foundation.rs foreign_bots): said on Play and on Mods, with a button
// that puts Loner-Strike's back (the other files are backed up first). Nothing is changed until
// it's clicked. (A "25th anniversary bots" pack, 2026-12-22: its ReGameDLL and bot files were
// kept by setup, and the bots quietly played without Loner-Strike's brain.)
import { useState } from "react";
import { postJson, useActions } from "../api";
import { gameTitle } from "../games";
import { serverText, useT } from "../i18n";
import { reloadAppInfo } from "../queries";
import type { AppInfo } from "../types";
import { BusyButton, useToast } from "../ui";

type Reply = { ok?: boolean; message?: string; error?: string };

export function ForeignBots({ app }: { app: AppInfo | null }) {
  const { t } = useT("setup");
  const { run, busy } = useActions();
  const toast = useToast();
  const [done, setDone] = useState<string[]>([]);
  const g = app?.game;
  const f = g?.foreign_bots;
  if (!g || g.dedicated || !f) return null;
  const game = gameTitle(g.id);
  const put = (what: "brain" | "files") =>
    run(`foreign:${what}:${g.id}`, async () => {
      const path = what === "brain" ? "/api/setup/use-our-brain" : "/api/setup/use-our-bot-files";
      const r = await postJson<Reply>(path, { hl: g.hl, game: g.id }).catch((): Reply => ({ ok: false, error: t("brain.unreachable") }));
      if (!r.ok) return toast(r.error ? serverText(r) : t("brain.failed"), true);
      setDone((d) => [...d, r.message ? serverText(r, "message") : t("brain.done")]);
      reloadAppInfo();
    }, t("brain.replacing"));
  return (
    <>
      {done.map((d) => <p key={d} className="other-brain ok" role="status">{d}</p>)}
      {f.brain && (
        <div className="other-brain" role="group" aria-label={t("brain.label", { game })} data-foreign="brain">
          <p><b>{t("brain.title", { game })}</b> {t("foreign.brainText")}</p>
          <BusyButton className="btn primary" busy={busy(`foreign:brain:${g.id}`)} label={t("brain.use")} busyLabel={t("brain.busy")} onClick={() => put("brain")} />
        </div>
      )}
      {f.files.length > 0 && (
        <div className="other-brain" role="group" aria-label={t("foreign.filesTitle", { game })} data-foreign="files">
          <p><b>{t("foreign.filesTitle", { game })}</b> {t("foreign.filesText", { files: f.files.join(", ") })}</p>
          <BusyButton className="btn" busy={busy(`foreign:files:${g.id}`)} label={t("foreign.filesUse")} busyLabel={t("brain.busy")} onClick={() => put("files")} />
        </div>
      )}
    </>
  );
}
