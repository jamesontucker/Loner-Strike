// Recruit's three ways (UX-d P4): how a new player joins this clan, Tryouts, Transfers or one you make,
// and whether each is open now: Tryouts while candidates wait in #findclan (tryouts.rs open), Transfers
// only in a Full living world and until the roster lock (transfers.rs), Make a player always.
import { useT } from "../../../i18n";
import type { TabProps } from "../tabProps";
import { featureOn } from "./Links";
import { openMore } from "./pages";
import "./people.css";

export function JoinWays({ view, openTab, here }: Pick<TabProps, "view" | "openTab"> & { /** the page it's on: its own way says "below" */ here: "make" | "tryouts" }) {
  const { t } = useT("career");
  const c = view.career;
  const tf = view.more?.transfers;
  const transfers = !!tf?.on && featureOn(view, "transfers");
  const left = tf ? Math.max(0, tf.lockWeek - c.week + 1) : 0;
  const cands = c.players.filter((p) => p.clan === "trial").length;
  return (
    <section className="mp-box mp-join" data-join-ways aria-label={t("recruit.title")}>
      <h2 className="mp-join-h">{t("recruit.title")}</h2>
      <p className="mp-dim">{t("recruit.sub", { clan: c.clan.name })}</p>
      <ol className="mp-join-ways">
        <li data-join="tryouts">
          <b>{t("recruit.tryouts")}</b>
          <span className="mp-dim">{t("recruit.tryoutsWhat")}</span>
          {view.tryouts ? (
            <span className="mp-join-state ok">
              {t("recruit.tryoutsOpen", { count: cands })}{" "}
              {here !== "tryouts" && <button type="button" className="link inline" onClick={() => openTab("tryouts")}>{t("recruit.openTryouts")}</button>}
            </span>
          ) : (
            <span className="mp-join-state">{t("recruit.tryoutsClosed")}</span>
          )}
        </li>
        <li data-join="transfers">
          <b>{t("recruit.transfers")}</b>
          <span className="mp-dim">{t("recruit.transfersWhat")}</span>
          {!transfers ? (
            <span className="mp-join-state">
              {t("recruit.transfersOff")}{" "}
              <button type="button" className="link inline" onClick={() => openMore(openTab as never, "m-world")}>{t("recruit.livingWorld")}</button>
            </span>
          ) : tf!.locked || left <= 0 ? (
            <span className="mp-join-state">{t("recruit.transfersLocked")}</span>
          ) : (
            <span className="mp-join-state ok">
              {t("recruit.transfersOpen", { count: left })}{" "}
              <button type="button" className="link inline" onClick={() => openMore(openTab as never, "m-transfers")}>{t("recruit.openTransfers")}</button>
            </span>
          )}
        </li>
        <li data-join="make">
          <b>{t("recruit.make")}</b>
          <span className="mp-dim">{t("recruit.makeWhat")}</span>
          <span className="mp-join-state ok">
            {here === "make" ? t("recruit.makeHere") : <button type="button" className="link inline" onClick={() => openMore(openTab as never, "m-make")}>{t("recruit.openMake")}</button>}
          </span>
        </li>
      </ol>
    </section>
  );
}
