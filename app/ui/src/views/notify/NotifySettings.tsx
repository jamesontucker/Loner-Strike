// Career's desktop notifications (app/src-tauri/src/careernotify.rs, career/alerts.rs): their one
// home is Settings › Notifications (with ux4's sections, its own "Notifications" part); Career ›
// Settings and the Real time setup link here and carry the "keep running in the tray" switch, the
// same setting. The phone page shows the same moments and the next nights (CareerReminders).

import { useQuery } from "@tanstack/react-query";
import { getJsonAt, ON_THIS_COMPUTER, postJson, useActions, useActivity } from "../../api";
import { queryClient } from "../../queries";
import { useNav } from "../../store";
import { hasText, isPseudo, serverText, tr, useLang, useT } from "../../i18n";
import { BusyButton, Switch, useToast } from "../../ui";
import "./notify.css";
import { useEffect } from "react";
import { DocsLink } from "../DocsLink";

export type NotifyKind = { id: string; on: boolean; preset: boolean; set: boolean };
export type NotifySettings = { on: boolean; kinds: Record<string, boolean>; quietOn: boolean; quietFrom: number; quietTo: number; backgroundOnly: boolean; batch: boolean; idleNudge: boolean; tray: boolean };
export type Moment = { id: string; kind: string; career: string; title: string; body: string; open: string; at: number; state: string };
export type NextNight = { career: string; clan: string; night: string; kind: string; vs: string; map: string; at: number | null; realtime: boolean; open: string };
/** Career's notification messages (career/alerts.rs, careernotify.rs): the system shows them, so
 *  their words in the app's language go to careernotify.rs (useNotifyWords) */
export const NOTIFY_KEYS = [
  "andMore", "champions", "cup", "dm", "earned", "earnedBy", "earnedTrophy", "earnedTrophyBy", "idle", "many", "manyAwards", "manyMessages", "manyResults", "manySims", "manyTaunts",
  "message", "poach", "poachFrom", "result", "salty", "scrim", "sim", "taunt", "test", "title", "titleAll", "worlds",
  "what.award", "what.clutch", "what.engrave", "what.lanGold", "what.lanSilver", "what.mvp", "what.trophy",
].map((k) => `career.notify.${k}`).concat(["career.remindBlocked", "career.remindNow", "career.remindSoon"]);
const PLURAL_FORMS = ["zero", "one", "two", "few", "many", "other"];

let sentWords = "";
/** The notification messages in the app's language, to the app (from this computer's own window
 *  only, at start and whenever the language changes): each key's text with its {{placeholders}},
 *  a plural key's forms, and which form each count 0-199 takes. App.tsx. */
export function useNotifyWords() {
  const lang = useLang((s) => s.lang);
  const rev = useLang((s) => s.rev);
  useEffect(() => {
    if (!ON_THIS_COMPUTER || isPseudo(lang) || sentWords === lang) return;
    sentWords = lang;
    let rules: Intl.PluralRules | null = null;
    try {
      rules = new Intl.PluralRules(lang);
    } catch {
      rules = null;
    }
    const cats = Array.from({ length: 200 }, (_, n) => (rules ? rules.select(n) : n === 1 ? "one" : "other"));
    const texts: Record<string, string> = {};
    const plurals: Record<string, Record<string, string>> = {};
    for (const k of NOTIFY_KEYS) {
      const forms = PLURAL_FORMS.filter((f) => hasText(`server:${k}_${f}`));
      if (forms.length) plurals[k] = Object.fromEntries(forms.map((f) => [f, tr(`server:${k}_${f}`)]));
      else if (hasText(`server:${k}`)) texts[k] = tr(`server:${k}`);
    }
    postJson("/api/app/notifications/words", { lang, cats, texts, plurals }).catch(() => {
      sentWords = "";
    });
  }, [lang, rev]);
}

export type NotifyInfo = { settings: NotifySettings; preset: string; kinds: NotifyKind[]; permission: "granted" | "denied" | "notAsked" | "unknown"; recent: Moment[]; next: NextNight[]; realtime: boolean; trayAvailable: boolean; platform: string };
type Answer = Partial<NotifyInfo> & { ok?: boolean; error?: string; permission?: NotifyInfo["permission"] };

export const NOTIFY = ["careerNotify"];
/** The settings, the moments and the next nights (one key, so every place shows the same) */
export const useNotify = (refetch = 0) => useQuery({ queryKey: NOTIFY, queryFn: ({ signal }) => getJsonAt<NotifyInfo>("/api/app/notifications", null, signal), staleTime: 15000, refetchInterval: refetch || false });

/** Changing them (busy keys "notify:<what>"), with a toast when it can't */
export function useNotifySet() {
  const toast = useToast();
  const { run, busy } = useActions();
  // (the running actions, for one "Saving…" line under the section)
  const running = useActivity();
  const saving = tr("settings:careerNotify.saving");
  const set = (what: string, body: Record<string, unknown>) =>
    run(`notify:${what}`, async () => {
      const r = await postJson<Answer>("/api/app/notifications", body).catch((): Answer => ({ error: tr("settings:unreachable") }));
      if (r.error || r.ok === false) return toast(serverText(r), true);
      queryClient.setQueryData(NOTIFY, r);
    }, saving);
  const anyBusy = (prefix = "notify:") => running.some(([k]) => k.startsWith(prefix));
  return { set, busy, anyBusy, saving };
}

/** "8:30 PM"-style text for an <input type=time> value and back */
const toInput = (m: number) => `${String(Math.floor(m / 60) % 24).padStart(2, "0")}:${String(m % 60).padStart(2, "0")}`;
const fromInput = (v: string) => {
  const [h, m] = v.split(":").map((x) => parseInt(x, 10));
  return Number.isFinite(h) && Number.isFinite(m) ? (h * 60 + m) % 1440 : null;
};

const isMac = (p: string) => p === "macos";
/** "menu bar" on a Mac, "tray" elsewhere */
export const trayWord = (platform?: string) => (isMac(platform ?? (/Mac/.test(navigator.platform) ? "macos" : "")) ? "menuBar" : "tray");

/** The "keep running in the tray while a Real time career is active" switch (Settings, Career ›
 *  Settings and the Real time setup show this one setting) */
export function KeepRunning({ info, compact }: { info: NotifyInfo | undefined; compact?: boolean }) {
  const { t } = useT("settings");
  const { set, busy } = useNotifySet();
  const word = trayWord(info?.platform);
  const off = info?.trayAvailable === false;
  return (
    <div className={`row between setting-line toggle notify-keep${compact ? " compact" : ""}`}>
      <div>
        <b>{t(`careerNotify.keep.${word}.title`)}</b>
        <p className="muted">{t(`careerNotify.keep.${word}.note`)}</p>
        {off && <p className="muted small-note">{t("careerNotify.keep.unavailable")}</p>}
        {busy("notify:tray") && (
          <p className="muted small-note" role="status"><span className="spinner" aria-hidden="true" /> {tr("settings:careerNotify.saving")}</p>
        )}
      </div>
      <Switch on={!!info?.settings?.tray} label={t(`careerNotify.keep.${word}.title`)} disabled={!info || !!off || busy("notify:tray")} onChange={(v) => set("tray", { tray: v })} />
    </div>
  );
}

/** Settings › Notifications: Career's part */
export function CareerNotifySettings() {
  const { t } = useT("settings");
  const toast = useToast();
  const q = useNotify();
  const info = q.data;
  const s = info?.settings;
  const { set, busy, anyBusy } = useNotifySet();
  const { run } = useActions();
  const off = !s?.on;
  const changed = info?.kinds?.some((k) => k.set);
  const askPermission = () =>
    run("notify:permission", async () => {
      const r = await postJson<Answer>("/api/app/notifications/permission", {}).catch((): Answer => ({ error: tr("settings:unreachable") }));
      if (r.error) return toast(serverText(r), true);
      await queryClient.invalidateQueries({ queryKey: NOTIFY });
    }, t("careerNotify.permission.asking"));
  const systemSettings = () =>
    run("notify:system", async () => {
      const r = await postJson<Answer>("/api/app/notifications/system-settings", {}).catch((): Answer => ({ error: tr("settings:unreachable") }));
      if (r.error || r.ok === false) toast(serverText(r), true);
    }, t("careerNotify.permission.opening"));
  const test = () =>
    run("notify:test", async () => {
      const r = await postJson<Answer>("/api/app/notifications/test", {}).catch((): Answer => ({ error: tr("settings:unreachable") }));
      if (r.error || r.ok === false) return toast(serverText(r), true);
      toast(t("careerNotify.test.sent"));
    }, t("careerNotify.test.sending"));
  const platform = info?.platform ?? "";
  return (
    <div className="career-notify" id="settings-career-notify">
      <h3 className="notify-h">
        {t("careerNotify.title")} <DocsLink to="career-notifications" what={t("careerNotify.title")} />
      </h3>
      <p className="muted notify-lead">{t("careerNotify.note")}</p>
      {/* (both open something on the computer's screen: never from the phone, F7-02) */}
      {info && ON_THIS_COMPUTER && isMac(platform) && info.permission === "denied" && (
        <div className="banner notify-perm warn" role="status">
          <div>
            <b>{t("careerNotify.permission.deniedTitle")}</b>
            <p className="muted">{t("careerNotify.permission.denied")}</p>
          </div>
          <BusyButton className="btn" busy={busy("notify:system")} label={t("careerNotify.permission.openSettings")} busyLabel={t("careerNotify.permission.opening")} onClick={() => void systemSettings()} />
        </div>
      )}
      {info && ON_THIS_COMPUTER && isMac(platform) && info.permission === "notAsked" && s?.on && (
        <div className="banner notify-perm" role="status">
          <div>
            <b>{t("careerNotify.permission.askTitle")}</b>
            <p className="muted">{t("careerNotify.permission.ask")}</p>
          </div>
          <BusyButton className="btn primary" busy={busy("notify:permission")} label={t("careerNotify.permission.allow")} busyLabel={t("careerNotify.permission.asking")} onClick={() => void askPermission()} />
        </div>
      )}
      <div className="panel settings-list notify-panel">
        <div className="row between setting-line toggle">
          <div>
            <b>{t("careerNotify.master")}</b>
            <p className="muted">{t("careerNotify.masterNote")}</p>
          </div>
          <Switch on={!!s?.on} label={t("careerNotify.master")} disabled={!s || busy("notify:on")} onChange={(v) => set("on", { on: v })} />
        </div>
      </div>

      <div className={`panel settings-list notify-panel${off ? " notify-off" : ""}`} aria-disabled={off || undefined}>
        <div className="notify-sub row between">
          <div>
            <b>{t("careerNotify.what")}</b>
            <p className="muted">{t("careerNotify.whatNote", { preset: t(`careerNotify.presets.${info?.preset ?? "standard"}`) })}</p>
          </div>
          {changed && <BusyButton className="btn link inline" busy={busy("notify:reset")} label={t("careerNotify.reset")} busyLabel={t("careerNotify.saving")} disabled={off} onClick={() => void set("reset", { resetKinds: true })} />}
        </div>
        {(info?.kinds ?? []).map((k) => (
          <div key={k.id} className="row between setting-line toggle">
            <div>
              <b>
                {t(`careerNotify.kinds.${k.id}.name`)}
                {k.set && k.on !== k.preset && <span className="notify-changed">{t("careerNotify.changed")}</span>}
              </b>
              <p className="muted">{t(`careerNotify.kinds.${k.id}.note`)}</p>
            </div>
            <Switch on={k.on} label={t(`careerNotify.kinds.${k.id}.name`)} disabled={off || busy(`notify:kind:${k.id}`)} onChange={(v) => set(`kind:${k.id}`, { kinds: { [k.id]: v === k.preset ? null : v } })} />
          </div>
        ))}
        <div className="row between setting-line toggle">
          <div>
            <b>{t("careerNotify.idle")}</b>
            <p className="muted">{t("careerNotify.idleNote")}</p>
          </div>
          <Switch on={!!s?.idleNudge} label={t("careerNotify.idle")} disabled={off || busy("notify:idle")} onChange={(v) => set("idle", { idleNudge: v })} />
        </div>
      </div>

      <div className={`panel settings-list notify-panel${off ? " notify-off" : ""}`} aria-disabled={off || undefined}>
        <div className="notify-sub">
          <b>{t("careerNotify.how")}</b>
        </div>
        <div className="row between setting-line toggle">
          <div>
            <b>{t("careerNotify.background")}</b>
            <p className="muted">{t("careerNotify.backgroundNote")}</p>
          </div>
          <Switch on={!!s?.backgroundOnly} label={t("careerNotify.background")} disabled={off || busy("notify:bg")} onChange={(v) => set("bg", { backgroundOnly: v })} />
        </div>
        <div className="row between setting-line toggle">
          <div>
            <b>{t("careerNotify.batch")}</b>
            <p className="muted">{t("careerNotify.batchNote")}</p>
          </div>
          <Switch on={!!s?.batch} label={t("careerNotify.batch")} disabled={off || busy("notify:batch")} onChange={(v) => set("batch", { batch: v })} />
        </div>
        <div className="setting-line notify-quiet">
          <div className="row between toggle notify-quiet-top">
            <div>
              <b>{t("careerNotify.quiet")}</b>
              <p className="muted">{t("careerNotify.quietNote")}</p>
            </div>
            <Switch on={!!s?.quietOn} label={t("careerNotify.quiet")} disabled={off || busy("notify:quiet")} onChange={(v) => set("quiet", { quietOn: v })} />
          </div>
          {s?.quietOn && (
            <div className="notify-times">
              <label>
                <span className="muted">{t("careerNotify.from")}</span>
                <input type="time" value={toInput(s.quietFrom)} disabled={off} onChange={(e) => { const m = fromInput(e.target.value); if (m !== null) void set("quietFrom", { quietFrom: m }); }} />
              </label>
              <label>
                <span className="muted">{t("careerNotify.to")}</span>
                <input type="time" value={toInput(s.quietTo)} disabled={off} onChange={(e) => { const m = fromInput(e.target.value); if (m !== null) void set("quietTo", { quietTo: m }); }} />
              </label>
            </div>
          )}
        </div>
        <div className="setting-line">
          <p className="muted notify-fixed">{t("careerNotify.inGame")}</p>
        </div>
      </div>

      {ON_THIS_COMPUTER && (
        <div className="panel settings-list notify-panel">
          <KeepRunning info={info} />
          <div className="row between setting-line notify-test">
            <div>
              <b>{t("careerNotify.test.title")}</b>
              <p className="muted">{t(`careerNotify.click.${platform === "windows" ? "windows" : isMac(platform) ? "mac" : "linux"}`)}</p>
            </div>
            <BusyButton className="btn" busy={busy("notify:test")} label={t("careerNotify.test.send")} busyLabel={t("careerNotify.test.sending")} disabled={!info} onClick={() => void test()} />
          </div>
        </div>
      )}
      {anyBusy("notify:") && !busy("notify:tray") && (
        <p className="muted small-note notify-saving" role="status"><span className="spinner" aria-hidden="true" /> {t("careerNotify.saving")}</p>
      )}
    </div>
  );
}

/** Career › Settings: one line with how they stand, a link to Settings, and the tray switch on
 *  Real time */
export function CareerNotifyLine({ realtime }: { realtime: boolean }) {
  const { t } = useT("settings");
  const info = useNotify().data;
  const on = info?.kinds?.filter((k) => k.on).length ?? 0;
  return (
    <div className="notify-line">
      <p className="rooms-small rooms-dim">
        {!info ? t("careerNotify.loading") : info.settings?.on ? t("careerNotify.summary", { on, all: (info.kinds?.length ?? 0) }) : t("careerNotify.summaryOff")}{" "}
        <button type="button" className="link inline" onClick={() => useNav.getState().go("settings", "notifications")}>{t("careerNotify.open")}</button>
      </p>
      {realtime && ON_THIS_COMPUTER && <KeepRunning info={info} compact />}
    </div>
  );
}
