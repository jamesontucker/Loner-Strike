// Play's quick link back into Career (CAREER-PLAN.md: Play stays as it is, with a
// "Continue your career" link). Small on purpose: the Career page itself loads on its own.
import { useQuery } from "@tanstack/react-query";
import { useEffect, useState } from "react";
import { getJson, ON_THIS_COMPUTER } from "../../api";
import { useT } from "../../i18n";
import { useCareerHint } from "../../hubs";
import { useNav } from "../../store";
import type { Summary } from "./types";

export function ContinueCareer() {
  const { t } = useT("career");
  const go = useNav((s) => s.go);
  const q = useQuery({ queryKey: ["careers"], queryFn: () => getJson<{ careers: Summary[] }>("/api/career"), staleTime: 30_000, retry: 0 });
  const c = q.data?.careers?.[0];
  if (!c) return null;
  return (
    <p className="continue-career">
      {/* (its own season, not "Spring" every season; F-21) */}
      <span>{t("continue.lineSeason", { clan: c.clan, season: t(`seasons.${String(c.season || "spring").toLowerCase()}`), year: c.year, week: c.week })}</span>
      <button type="button" className="link inline" onClick={() => go("career")}>{t("continue.go")}</button>
    </p>
  );
}

// ---- "New in 2.0: Career" on Play, once (its seen flag: hubs.ts useCareerHint) -------------
const PHONE = "(max-width: 760px), (pointer: coarse) and (max-height: 500px)";

/** Play's one-time card: Career is new in 2.0. Not on a phone, not without a game (Play shows
 *  the no-game help then), and not when there's a career already (ContinueCareer is there). */
export function CareerHint() {
  const { t } = useT("career");
  const done = useCareerHint((s) => s.done);
  const [phone, setPhone] = useState(() => window.matchMedia(PHONE).matches);
  useEffect(() => {
    const m = window.matchMedia(PHONE);
    const on = () => setPhone(m.matches);
    m.addEventListener("change", on);
    return () => m.removeEventListener("change", on);
  }, []);
  const q = useQuery({ queryKey: ["careers"], queryFn: () => getJson<{ careers: Summary[] }>("/api/career"), staleTime: 30_000, retry: 0, enabled: !done });
  if (done || phone || !ON_THIS_COMPUTER || !q.data || (q.data.careers?.length ?? 0) > 0) return null;
  return (
    <div className="career-hint" role="note">
      <span className="career-hint-text"><b>{t("hint.new")}</b> {t("hint.line")}</span>
      <button type="button" className="btn small" onClick={() => useNav.getState().go("career")}>{t("hint.open")}</button>
      <button type="button" className="btn small icon quiet career-hint-x" aria-label={t("hint.hide")} title={t("hint.hide")} onClick={() => useCareerHint.getState().finish()}>×</button>
    </div>
  );
}
