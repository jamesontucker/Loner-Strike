// A setup of the player's game that didn't finish last time (setup/mod.rs unfinished): the app
// was closed or killed while it ran. Said at the top at the next start, with Finish setup (the
// same setup again: what's in stays, the rest goes in), Repair (Library › Mods) and Not now.
// (r62 Windows bench, finding 8: killed at "Installing Parachute", the next start said nothing.)
import { useQuery } from "@tanstack/react-query";
import { getJsonAt, postJson, useActions } from "../api";
import { gameTitle } from "../games";
import { serverText, useT } from "../i18n";
import { queryClient, useSetupJob } from "../queries";
import { useNav } from "../store";
import { Banner, BusyButton, useToast } from "../ui";

type Unfinished = { hl: string; games: string[]; components: string[]; started: number };

export function UnfinishedSetup() {
  const { t } = useT("setup");
  const toast = useToast();
  const { run, busy } = useActions();
  const q = useQuery({
    queryKey: ["setupUnfinished"],
    queryFn: ({ signal }) => getJsonAt<{ unfinished: Unfinished | null }>("/api/setup/unfinished", null, signal),
    staleTime: Infinity,
  });
  const job = useSetupJob().data;
  const u = q.data?.unfinished;
  if (!u || job?.state === "running") return null;
  const games = u.games.length > 1 ? t("review.gamesJoin", { first: gameTitle(u.games[0]), second: gameTitle(u.games[1]) }) : gameTitle(u.games[0] ?? "cstrike");
  const done = () => queryClient.setQueryData(["setupUnfinished"], { unfinished: null });
  const finish = () =>
    run("setup:finish-unfinished", async () => {
      const r = await postJson<{ ok?: boolean; error?: string }>("/api/setup/install", { hl: u.hl, games: u.games, components: u.components }).catch(() => ({ error: t("startFailed") }));
      if (r.error) return toast(serverText(r) || t("startFailed"), true);
      done();
      // (setup's own progress, as on the first run)
      await queryClient.refetchQueries({ queryKey: ["setupJob"] });
      useNav.getState().setSetupOpen(true);
    }, t("starting"));
  const later = () =>
    run("setup:dismiss-unfinished", async () => {
      await postJson("/api/setup/unfinished/dismiss", {}).catch(() => null);
      done();
    }, t("unfinished.saving"));
  return (
    <div data-unfinished-setup>
      <Banner
        action={
          <div className="row">
            <BusyButton className="btn primary" busy={busy("setup:finish-unfinished")} label={t("unfinished.finish")} busyLabel={t("starting")} onClick={finish} />
            <button type="button" className="btn" onClick={() => useNav.getState().go("mods", "repair")}>{t("unfinished.repair")}</button>
            <BusyButton className="btn" busy={busy("setup:dismiss-unfinished")} label={t("unfinished.later")} busyLabel={t("unfinished.saving")} onClick={later} />
          </div>
        }
      >
        <b>{t("unfinished.title")}</b> {t("unfinished.text", { games })}
      </Banner>
    </div>
  );
}
