// Play's quick link back into Career (CAREER-PLAN.md: Play stays as it is, with a
// "Continue your career" link). Small on purpose: the Career page itself loads on its own.
import { useQuery } from "@tanstack/react-query";
import { getJson } from "../../api";
import { useT } from "../../i18n";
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
      <span>{t("continue.line", { clan: c.clan, year: c.year, week: c.week })}</span>
      <button type="button" className="link inline" onClick={() => go("career")}>{t("continue.go")}</button>
    </p>
  );
}
