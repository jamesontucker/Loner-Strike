// The overlay's settings, the whole app's (the UX audit's M6, mockup b): their one home is
// Settings › Overlay. Career › Overlay keeps a line with their values and a link here; the phone
// page's switch is Settings › Phone's (the same one), linked from here.

import { useQuery } from "@tanstack/react-query";
import { getJsonAt, ON_THIS_COMPUTER, postJson, useActions } from "../../api";
import { crossGo } from "../../hubs";
import { queryClient } from "../../queries";
import { useNav } from "../../store";
import type { PhoneInfo } from "../../types";
import { tr, Trans, useT } from "../../i18n";
import { BusyButton, SectionHead, Sheet, Switch, useConfirm, useToast } from "../../ui";
import { createContext, lazy, Suspense, useContext, useEffect, useState, type ReactNode } from "react";
import type { View as CareerView } from "../career/types";

const OverlayTab = lazy(() => import("../career/OverlayTab"));

/** What the overlay looks like (the old Career › Overlay page), with your career's night in it */
function OverlayLooks({ id }: { id: string }) {
  const [view, setView] = useState<CareerView | null>(null);
  useEffect(() => {
    if (id) void getJsonAt<CareerView>(`/api/career/${encodeURIComponent(id)}`, null).then((v) => v && "career" in v && setView(v)).catch(() => undefined);
  }, [id]);
  if (!view) return <p className="faint">{tr("career:overlay2.noCareer")}</p>;
  return <OverlayTab view={view} setView={setView} openTab={() => undefined} />;
}
import type { Summary as CareerSummary } from "../career/types";

/** overlay.rs settings_json: `conflict` is the player's own command on the key (then it isn't
 *  bound); `fullscreen`: the game looks to be in true fullscreen, where the overlay can't show */
export type OvSettings = { borderless: boolean; menu: boolean; key_on: boolean; key: string; keys: string[]; conflict: string | null; fullscreen: boolean; told_fullscreen: boolean;
  /** Play would start the game borderless now: only when the game is set to the screen's size (gamevideo.rs) */
  borderless_used?: boolean;
  /** the size the game is set to (null: none picked yet) */
  game_size?: [number, number] | null };
type OvSwitch = "borderless" | "menu" | "key_on";

/** Windows: a game in true fullscreen minimizes when the overlay takes the focus */
const ON_WINDOWS = /Win/.test(navigator.platform || navigator.userAgent);

/** The game's key names as the page's keyboard events call them (overlay.rs KEYS) */
const DOM_KEYS: Record<string, string> = { ins: "Insert", del: "Delete", home: "Home", end: "End", pgup: "PageUp", pgdn: "PageDown", pause: "Pause" };
export const domKey = (k: string) => DOM_KEYS[k] ?? k.toUpperCase();
/** How a key is shown: F9, Insert, Page Up… */
export const keyLabel = (k: string) => ({ pgup: "Page Up", pgdn: "Page Down" })[k] ?? domKey(k);
// (the same keys as Settings › Phone and Career's pages, so every place shows the same values)
export const OVS = ["overlaySettings"];
const PHONE = ["appPhone"];

/** The overlay's settings and the phone page, with their setters (busy keys "overlay:set:<what>"). */
export function useOverlaySettings() {
  const toast = useToast();
  const { run, busy } = useActions();
  const ovs = useQuery({ queryKey: OVS, queryFn: ({ signal }) => getJsonAt<OvSettings>("/api/app/overlay/settings", null, signal), enabled: ON_THIS_COMPUTER });
  const phone = useQuery({ queryKey: PHONE, queryFn: ({ signal }) => getJsonAt<PhoneInfo>("/api/app/phone", null, signal), staleTime: 300000, enabled: ON_THIS_COMPUTER });
  const saving = tr("career:overlay2.saving");
  const save = (what: string, body: Record<string, unknown>) =>
    run(`overlay:set:${what}`, async () => {
      const r = await postJson<OvSettings & { error?: string }>("/api/app/overlay/settings", body).catch(() => ({ error: tr("career:errors.unreachable") }) as { error: string });
      if ("error" in r && r.error) return toast(r.error, true);
      queryClient.setQueryData(OVS, r);
    }, saving);
  const set = (what: OvSwitch, on: boolean) => save(what, { [what]: on });
  const setKey = (key: string) => save("key", { key });
  const openKey = "overlay:open";
  const open = () =>
    run(openKey, async () => {
      const r = await postJson<{ ok: boolean; open?: boolean; error?: string }>("/api/app/overlay", { on: true }).catch(() => ({ ok: false, error: tr("career:errors.unreachable") }));
      if (!r.ok) toast(r.error || tr("career:errors.unreachable"), true);
    }, tr("career:overlay2.opening"));
  return { ovs: ovs.data, phone: phone.data, set, setKey, save, busy, open, opening: busy(openKey) };
}

/** Opens Settings on its Overlay section (or Phone), with a Back to pill to where you were. */
export function openSettingsAt(part: "overlay" | "phone", ask: ReturnType<typeof useConfirm> | null, from?: { key: string; label: string }) {
  const nav = useNav.getState();
  if (nav.section === "settings") return nav.go("settings", part);
  void crossGo("settings", ask, from).then((ok) => ok && useNav.getState().go("settings", part));
}

/** "Open the overlay", busy while it opens. */
export function OpenOverlayButton({ className = "btn" }: { className?: string }) {
  const { t } = useT("career");
  const o = useOverlaySettings();
  if (!ON_THIS_COMPUTER) return null;
  return <BusyButton className={className} busy={o.opening} label={t("overlay2.open")} busyLabel={t("overlay2.opening")} onClick={o.open} />;
}

/** Settings › Overlay: the two switches, the phone page (Settings › Phone's switch) and what it
 *  looks like (Career › Overlay). */
export function OverlaySettingsSection({ onPhone }: { onPhone: () => void }) {
  const { t } = useT("settings");
  const o = useOverlaySettings();
  const careers = useQuery({
    queryKey: ["careers-side", null],
    queryFn: ({ signal }) => getJsonAt<{ careers?: CareerSummary[] }>("/api/career", null, signal),
    retry: 0,
  });
  const hasCareer = (careers.data?.careers?.length ?? 0) > 0;
  const sw = (what: OvSwitch, label: string, note: ReactNode) => {
    const saving = o.busy(`overlay:set:${what}`);
    return (
      <div className="row between setting-line toggle">
        <div>
          <b>{label}</b>
          <p className="muted" aria-live="polite">{saving ? <><span className="spinner" aria-hidden="true" /> {tr("career:overlay2.saving")}</> : note}</p>
        </div>
        <Switch on={!!o.ovs?.[what]} label={label} disabled={!ON_THIS_COMPUTER || !o.ovs || saving} onChange={(v) => o.set(what, v)} />
      </div>
    );
  };
  // (borderless keeps the player's resolution: at another size than the screen's it isn't used, and says so)
  const ask = useConfirm();
  const other = o.ovs?.borderless && o.ovs.borderless_used === false ? o.ovs.game_size : null;
  const openVideo = () => {
    try {
      localStorage.setItem("ls-tools-playercfg-tab", "video");
    } catch {
      /* the page opens on its last tab */
    }
    void crossGo("tools:playercfg", ask);
  };
  const borderlessNote = other ? (
    <Trans t={(k, v) => tr(`career:${k}`, v)} k="overlay2.borderlessOtherSize" vars={{ size: `${other[0]} × ${other[1]}` }} components={{ link: <button type="button" className="link inline" onClick={openVideo} /> }} />
  ) : o.ovs && !o.ovs.borderless && (ON_WINDOWS || o.ovs.fullscreen) ? (
    tr("career:overlay2.borderlessOffWin")
  ) : (
    tr("career:overlay2.borderlessSub")
  );
  // (careerux: Career has no Overlay page now; what it looks like opens here, over Settings)
  const [looks, setLooks] = useState(false);
  const openCareerOverlay = () => setLooks(true);

  return (
    <>
      <SectionHead docs="overlay" title={t("overlay.title")} note={t("overlay.note")}>
        <OpenOverlayButton />
      </SectionHead>
      <div className="panel settings-list overlay-settings">
        {ON_THIS_COMPUTER ? (
          <>
            <OverlayKeySetting o={o} />
            {/* (off on Windows, or a game seen in true fullscreen: what that means for the overlay) */}
            {sw("borderless", tr("career:overlay2.borderless"), borderlessNote)}
            {/* (U-093: it takes the overlay key's place, so it says so) */}
            {sw("menu", tr("career:overlay2.menuKey"), tr("career:overlay2.menuKeyNote", { key: keyLabel(o.ovs?.key ?? "f9") }))}
          </>
        ) : (
          <p className="muted">{t("overlay.onComputer")}</p>
        )}
        <div className="row between setting-line">
          <div>
            <b>{tr("career:overlay2.phonePage")}</b>
            <p className="muted">{t("overlay.phoneNote", { state: o.phone?.enabled ? t("overlay.on") : t("overlay.off") })}</p>
          </div>
          <button type="button" className="link" onClick={onPhone}>{t("overlay.phoneLink")}</button>
        </div>
        {hasCareer && (
          <div className="row between setting-line">
            <div>
              <b>{t("overlay.looks")}</b>
              <p className="muted">{t("overlay.looksNote")}</p>
            </div>
            <button type="button" className="link" onClick={openCareerOverlay}>{t("overlay.looksLink")}</button>
            {looks && (
              <Sheet label={t("overlay.looksLink")} onClose={() => setLooks(false)} className="sheet overlay-looks-sheet">
                {/* (here in Settings, the preview's "Change in Settings › Overlay" just closes it) */}
                <InSettings.Provider value={() => setLooks(false)}>
                  <Suspense fallback={<p className="faint">…</p>}>
                    <OverlayLooks id={careers.data?.careers?.[0]?.id ?? ""} />
                  </Suspense>
                </InSettings.Provider>
              </Sheet>
            )}
          </div>
        )}
        {/* (U-092: only when What it looks like is there, which needs a career) */}
        {hasCareer && <p className="muted small-note">{t("overlay.moved")}</p>}
      </div>
    </>
  );
}

/** The overlay key: on (the app binds it in the game) and which key, with what it does and a key
 *  the player already uses said plainly. */
function OverlayKeySetting({ o }: { o: ReturnType<typeof useOverlaySettings> }) {
  const { t } = useT("settings");
  const v = o.ovs;
  const saving = o.busy("overlay:set:key_on") || o.busy("overlay:set:key");
  const key = keyLabel(v?.key ?? "f9");
  return (
    <div className="row between setting-line toggle overlay-key-setting">
      <div>
        <b>{t("overlay.key")}</b>
        <p className="muted" aria-live="polite">
          {saving ? <><span className="spinner" aria-hidden="true" /> {tr("career:overlay2.saving")}</> : v?.key_on && v.conflict ? <span className="warn-text">{t("overlay.keyTaken", { key, cmd: v.conflict })}</span> : t(v?.key_on === false ? "overlay.keyOff" : "overlay.keyNote", { key })}
        </p>
        {/* (U-093: with the in-game menu on, this key opens the menu, not the overlay) */}
        {!saving && v?.key_on && v.menu && !v.conflict && <p className="muted overlay-key-menu">{t("overlay.keyMenu")}</p>}
      </div>
      <div className="row nowrap overlay-key-pick">
        <select aria-label={t("overlay.keyPick")} value={v?.key ?? "f9"} disabled={!v || saving || !v.key_on} onChange={(e) => o.setKey(e.target.value)}>
          {(v?.keys ?? ["f9"]).map((k) => <option key={k} value={k}>{keyLabel(k)}</option>)}
        </select>
        <Switch on={!!v?.key_on} label={t("overlay.key")} disabled={!v || saving} onChange={(on) => o.set("key_on", on)} />
      </div>
    </div>
  );
}

/** set while the preview is open over Settings › Overlay: how to go back to it (close the sheet) */
const InSettings = createContext<(() => void) | null>(null);

/** The overlay preview's line: the values, and where they're changed. */
export function OverlaySettingsLine() {
  const { t } = useT("career");
  const ask = useConfirm();
  const close = useContext(InSettings);
  const o = useOverlaySettings();
  const v = (on: boolean | undefined) => (on === undefined ? "…" : on ? t("overlay2.on") : t("overlay2.off"));
  return (
    <div className="ovsetline">
      <p className="ovsetvals">{t("overlay2.values", { borderless: v(o.ovs?.borderless), menu: v(o.ovs?.menu), phone: v(o.phone?.enabled) })}</p>
      <button type="button" className="link" onClick={() => (close ? close() : openSettingsAt("overlay", ask, { key: "career", label: tr("nav:section.career") }))}>{t("overlay2.change")}</button>
    </div>
  );
}
