// The player's own game with another bot brain or a bot pack's files in it (app_api's
// game.foreign_bots, setup/foundation.rs foreign_bots): said on Play and on Mods, with a button
// that puts Loner-Strike's back (the other files are backed up first). Nothing is changed until
// it's clicked. (A "25th anniversary bots" pack, 2026-12-22: its ReGameDLL and bot files were
// kept by setup, and the bots quietly played without Loner-Strike's brain.)
// Also the host's owner rights there (game.owner_rights, game.rs owner_rights): what's missing
// altogether is put back by its button (POST /api/setup/owner-rights, backed up first); a line the
// player switched off or changed is only said, never touched. (Discord, 2026-12-22: no owner
// permission in their own game after reinstalling.)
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
  const o = g?.owner_rights;
  if (!g || g.dedicated || (!f && !o)) return null;
  const game = gameTitle(g.id);
  const PATHS = { brain: "/api/setup/use-our-brain", files: "/api/setup/use-our-bot-files", owner: "/api/setup/owner-rights" };
  const put = (what: keyof typeof PATHS) =>
    run(`foreign:${what}:${g.id}`, async () => {
      const path = PATHS[what];
      const r = await postJson<Reply>(path, { hl: g.hl, game: g.id }).catch((): Reply => ({ ok: false, error: t("brain.unreachable") }));
      if (!r.ok) return toast(r.error ? serverText(r) : t("brain.failed"), true);
      setDone((d) => [...d, r.message ? serverText(r, "message") : t("brain.done")]);
      reloadAppInfo();
    }, what === "owner" ? t("foreign.ownerBusy") : t("brain.replacing"));
  const missing = o?.users === "missing" || o?.admin === "missing";
  return (
    <>
      {done.map((d) => <p key={d} className="other-brain ok" role="status">{d}</p>)}
      {o && (
        <div className="other-brain" role="group" aria-label={t("foreign.ownerTitle")} data-foreign="owner">
          <p>
            <b>{t("foreign.ownerTitle")}</b>
            {o.users === "missing" && <> {t("foreign.ownerUsers")}</>}
            {o.users === "changed" && <> {t("foreign.ownerUsersChanged")}</>}
            {o.users === "unreadable" && <> {t("foreign.ownerUnreadable")}</>}
            {o.admin === "missing" && <> {t("foreign.ownerAdmin")}</>}
            {o.admin === "off" && <> {t("foreign.ownerAdminOff")}</>}
            {missing && <> {t("foreign.ownerFix")}</>}
          </p>
          {missing && <BusyButton className="btn primary" busy={busy(`foreign:owner:${g.id}`)} label={t("foreign.ownerUse")} busyLabel={t("foreign.ownerBusy")} onClick={() => put("owner")} />}
        </div>
      )}
      {f?.brain && (
        <div className="other-brain" role="group" aria-label={t("brain.label", { game })} data-foreign="brain">
          <p><b>{t("brain.title", { game })}</b> {t("foreign.brainText")}</p>
          <BusyButton className="btn primary" busy={busy(`foreign:brain:${g.id}`)} label={t("brain.use")} busyLabel={t("brain.busy")} onClick={() => put("brain")} />
        </div>
      )}
      {f && f.files.length > 0 && (
        <div className="other-brain" role="group" aria-label={t("foreign.filesTitle", { game })} data-foreign="files">
          <p><b>{t("foreign.filesTitle", { game })}</b> {t("foreign.filesText", { files: f.files.join(", ") })}</p>
          <BusyButton className="btn" busy={busy(`foreign:files:${g.id}`)} label={t("foreign.filesUse")} busyLabel={t("brain.busy")} onClick={() => put("files")} />
        </div>
      )}
    </>
  );
}
