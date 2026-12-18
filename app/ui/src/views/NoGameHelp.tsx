// What a page that needs the game says when Loner-Strike found no Counter-Strike 1.6 or Condition
// Zero on this computer: what needs it, where to get it (Steam), and the same two ways out as the
// first screen's "No game found" (Setup.tsx): Look again, Choose the game folder. (c13 Windows
// bench: after "Continue anyway" the store links were gone (B-W7); Host's New server and Career's
// Start career let a player fill everything in and only then said the game was missing (B-W1, B-W3).)
import { useRef, useState } from "react";
import { ON_THIS_COMPUTER, postJson } from "../api";
import { serverText, Trans, useT } from "../i18n";
import { queryClient, reloadAppInfo, reloadScan } from "../queries";
import type { AppInfo } from "../types";
import type { Scan } from "./Setup";
import { BusyButton, useToast } from "../ui";

export const STEAM_CS16 = "https://store.steampowered.com/app/10/";
export const STEAM_CZ = "https://store.steampowered.com/app/80/";

/** Where to get the game: the Steam store pages of CS 1.6 and Condition Zero. */
export function GetTheGame({ className = "no-game-store" }: { className?: string }) {
  const { t } = useT("common");
  const mac = navigator.platform.startsWith("Mac");
  return (
    <p className={className}>
      <Trans t={t} k="noGameHelp.store" components={{ cs: <a href={STEAM_CS16} target="_blank" rel="noreferrer" />, cz: <a href={STEAM_CZ} target="_blank" rel="noreferrer" /> }} />
      {mac && (
        <>
          {" "}
          <Trans t={t} k="noGameHelp.mac" components={{ how: <a href="https://lonerstrike.com/docs#mac" target="_blank" rel="noreferrer" /> }} />
        </>
      )}
    </p>
  );
}

/** Points Loner-Strike at a Half-Life folder it didn't find by itself, as the first screen does. */
export function useChooseGameFolder() {
  const { t } = useT("common");
  const toast = useToast();
  const [choosing, setChoosing] = useState(false);
  const choose = async () => {
    setChoosing(true);
    try {
      type Picked = { dir?: string | null; error?: string };
      const picked: Picked = await postJson<Picked>("/api/servers/pick-folder", { purpose: "game" }).catch((): Picked => ({ error: t("noGameHelp.pickerFailed") }));
      if (picked.error) return toast(serverText(picked), true);
      if (!picked.dir) return;
      const r = await postJson<{ error?: string }>("/api/app/game-folder", { dir: picked.dir }).catch(() => ({ error: t("noGameHelp.unreachable") }));
      if (r.error) return toast(serverText(r), true);
      toast(t("noGameHelp.found"));
      await Promise.all([reloadScan(), reloadAppInfo()]);
    } finally {
      setChoosing(false);
    }
  };
  return { choose, choosing };
}

/**
 * The block itself. `need` says what on this page needs the game (Host: servers; Career: the
 * nights); without it, the general line. `title` and `level` fit it to the page; `compact` leaves
 * out the hint about unusual folders (for a block inside another panel).
 */
export function NoGameHelp({ need, title, level = 3, compact, className = "panel no-game-help" }: { need?: string; title?: string; level?: 1 | 2 | 3; compact?: boolean; className?: string }) {
  const { t } = useT("common");
  const [looking, setLooking] = useState(false);
  // Look again found nothing (U-099): said, and the folder button is next
  const [still, setStill] = useState(false);
  const chooseRef = useRef<HTMLSpanElement>(null);
  const { choose, choosing } = useChooseGameFolder();
  const look = async () => {
    setLooking(true);
    setStill(false);
    try {
      await Promise.all([reloadScan(), reloadAppInfo()]);
      // (found: the page that showed this block shows the game instead)
      const found = !!queryClient.getQueryData<Scan>(["scan"])?.installs.length || queryClient.getQueriesData<AppInfo>({ queryKey: ["app"] }).some(([, a]) => !!a?.game);
      if (!found) {
        setStill(true);
        chooseRef.current?.querySelector("button")?.focus();
      }
    } finally {
      setLooking(false);
    }
  };
  const H = `h${level}` as "h1" | "h2" | "h3";
  return (
    <section className={className} data-testid="no-game-help">
      <H>{title ?? t("noGameHelp.title")}</H>
      <p className="measure">{need ?? t("noGameHelp.needs")}</p>
      <GetTheGame />
      {ON_THIS_COMPUTER ? (
        <>
          <div className="row">
            <BusyButton className="btn primary" busy={looking} label={t("noGameHelp.lookAgain")} busyLabel={t("noGameHelp.looking")} onClick={() => void look()} />
            <span ref={chooseRef} style={{ display: "contents" }}><BusyButton className="btn" busy={choosing} label={t("noGameHelp.choose")} busyLabel={t("noGameHelp.choosing")} onClick={() => void choose()} /></span>
          </div>
          {still && <p className="warnbox no-game-still measure" role="status">{t("noGameHelp.stillNone")}</p>}
          {!compact && <p className="muted small-note measure">{t("noGameHelp.hint")}</p>}
        </>
      ) : (
        <p className="muted small-note">{t("noGameHelp.onComputer")}</p>
      )}
    </section>
  );
}
