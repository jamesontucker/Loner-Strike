// The Steam Deck (deck.rs): Steam's on-screen keyboard for a tapped text box, the Deck's game
// controls on Play, and the keyboard's switch in Settings. Nothing shows on other computers.
import { useQuery } from "@tanstack/react-query";
import { useEffect } from "react";
import { getJsonAt, ON_THIS_COMPUTER, postJson, useActions } from "../../api";
import { queryClient } from "../../queries";
import { useT } from "../../i18n";
import { Switch } from "../../ui";
import { DocsLink } from "../DocsLink";
import "./deck.css";

export type DeckInfo = { deck: boolean; game_mode: boolean; keyboard: boolean };

/** This computer's answer (never a phone's: the keyboard and the controls are the Deck's own). */
export function useDeck() {
  return useQuery({
    queryKey: ["deck"],
    queryFn: ({ signal }) => getJsonAt<DeckInfo>("/api/app/deck", null, signal),
    enabled: ON_THIS_COMPUTER,
    staleTime: Infinity,
  });
}

const TEXT_TYPES = new Set(["", "text", "search", "email", "url", "password", "number", "tel"]);

/** A box the person types into (not a checkbox, a button or a read-only field). */
export function typesText(el: Element | null): el is HTMLElement {
  if (!el || !(el instanceof HTMLElement)) return false;
  if (el.isContentEditable) return true;
  if (el instanceof HTMLTextAreaElement) return !el.readOnly && !el.disabled;
  if (el instanceof HTMLInputElement) return TEXT_TYPES.has(el.type) && !el.readOnly && !el.disabled;
  return false;
}

/** Whether a tap or click should open Steam's keyboard: a finger on the screen always, and in
 *  Game Mode (no keyboard on the desk) a trackpad's click too. */
export function opensKeyboard(pointer: string | null, gameMode: boolean) {
  return pointer === "touch" || (gameMode && (pointer === "mouse" || pointer === "pen"));
}

/** Opens Steam's keyboard when a text box is tapped (App mounts it once). */
export function DeckKeyboard() {
  const info = useDeck().data;
  const on = !!info && (info.deck || info.game_mode) && info.keyboard;
  const gameMode = !!info?.game_mode;
  useEffect(() => {
    if (!on) return;
    let pointer: { type: string; at: number } | null = null;
    let opened = 0;
    const down = (e: PointerEvent) => {
      pointer = { type: e.pointerType, at: Date.now() };
    };
    // (a click, not focus: a second tap on the box that has focus opens it again after it was closed)
    const click = () => {
      setTimeout(() => {
        const el = document.activeElement;
        const recent = pointer && Date.now() - pointer.at < 1500 ? pointer.type : null;
        if (!typesText(el) || !opensKeyboard(recent, gameMode) || Date.now() - opened < 1200) return;
        opened = Date.now();
        // (the keyboard covers the bottom of the screen: the box moves up out of its way)
        if (el.getBoundingClientRect().bottom > window.innerHeight * 0.5) el.scrollIntoView({ block: "center" });
        void postJson("/api/app/deck/keyboard").catch(() => {});
      }, 0);
    };
    document.addEventListener("pointerdown", down, true);
    document.addEventListener("click", click, true);
    return () => {
      document.removeEventListener("pointerdown", down, true);
      document.removeEventListener("click", click, true);
    };
  }, [on, gameMode]);
  return null;
}

/** [button, key, what it does] for the Deck's layout (deck.json controls.rows.*) */
const ROWS = ["l4", "r4", "l5", "r5", "dpad", "lpad", "view"] as const;

/** Play: how to set the Deck's buttons for the game (Steam Input), on a Deck only. */
export function DeckControls() {
  const { t } = useT("deck");
  const info = useDeck().data;
  if (!info?.deck && !info?.game_mode) return null;
  return (
    <details className="panel deck-controls">
      <summary>
        <b>{t("controls.title")}</b>
        <span className="muted">{t("controls.summary")}</span>
      </summary>
      <p>{t("controls.where")}</p>
      <table className="deck-keys">
        <thead>
          <tr><th>{t("controls.button")}</th><th>{t("controls.key")}</th><th>{t("controls.does")}</th></tr>
        </thead>
        <tbody>
          {ROWS.map((r) => (
            <tr key={r}>
              <td>{t(`controls.rows.${r}.button`)}</td>
              <td><span className="deck-caps">{t(`controls.rows.${r}.key`).split(" ").map((k, i) => <span key={i} className="kbd">{k}</span>)}</span></td>
              <td>{t(`controls.rows.${r}.does`)}</td>
            </tr>
          ))}
        </tbody>
      </table>
      <p>{t("controls.chat")}</p>
      <p className="muted">{t("controls.rest")} <DocsLink to="steam-deck" what={t("controls.title")} /></p>
    </details>
  );
}

/** Settings › App: the keyboard's switch, on a Deck only. */
export function DeckSetting() {
  const { t } = useT("deck");
  const q = useDeck();
  const { run, busy } = useActions();
  const info = q.data;
  if (!info?.deck && !info?.game_mode) return null;
  const set = (keyboard: boolean) =>
    run("app:deck:keyboard", async () => {
      const r = await postJson<DeckInfo>("/api/app/deck", { keyboard });
      queryClient.setQueryData(["deck"], r);
    });
  return (
    <div className="row between setting-line toggle">
      <div>
        <b>{t("keyboard.title")}</b>
        <p className="muted">{info.game_mode ? t("keyboard.noteGameMode") : t("keyboard.note")}</p>
      </div>
      <Switch on={info.keyboard} label={t("keyboard.title")} disabled={busy("app:deck:keyboard")} onChange={set} />
    </div>
  );
}
