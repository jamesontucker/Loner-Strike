// Your bot friends in Career (career/friends.rs): first recruits at tryouts, and a ringer for the
// next night. Kept small: a list with one button each, and one picker.
import { useState } from "react";
import { postJson, useActions } from "../../api";
import { useT } from "../../i18n";
import { BusyButton, SectionHead, useToast } from "../../ui";
import { useBotFriends } from "../botfriends/api";
import "../botfriends/botfriends.css";
import { failed, type View } from "./types";

function usePostFriends(view: View, setView: (v: View) => void) {
  const { t } = useT("botfriends");
  const toast = useToast();
  return async (body: Record<string, unknown>) => {
    const r = await postJson<View | { ok: false; error: string }>(`/api/career/${encodeURIComponent(view.career.id)}/friends`, body).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
    if (failed(r)) {
      toast(r.error, true);
      return false;
    }
    setView(r);
    return true;
  };
}

/** Tryouts: your bot friends, each with Bring to tryouts */
export function FriendRecruits({ view, setView }: { view: View; setView: (v: View) => void }) {
  const { t } = useT("botfriends");
  const toast = useToast();
  const q = useBotFriends();
  const send = usePostFriends(view, setView);
  const { run, busy } = useActions();
  const friends = q.data?.friends ?? [];
  const inCareer = (id: string) => view.career.players.some((p) => p.friend === id && !p.ringer);
  return (
    <section className="bf-career" aria-label={t("career.recruitTitle")}>
      <SectionHead title={t("career.recruitTitle")} note={t("career.recruitNote")} />
      {friends.length ? (
        <ul className="bf-career-list">
          {friends.map((f) => (
            <li key={f.id} className="panel">
              <div>
                <b>{f.card.name}</b>
                <span className="muted">{t(`pos.${f.card.pos}`)} · {f.card.gun}</span>
              </div>
              {inCareer(f.id) ? (
                <span className="bf-mark">{t("career.there")}</span>
              ) : (
                <BusyButton className="btn" busy={busy(`career:friend:${f.id}`)} label={t("career.recruit")} busyLabel={t("career.recruiting")} onClick={() => run(`career:friend:${f.id}`, async () => { if (await send({ what: "recruit", friend: f.id })) toast(t("career.recruited", { name: f.card.name })); }, t("career.recruiting"))} />
              )}
            </li>
          ))}
        </ul>
      ) : (
        <p className="panel muted" style={{ padding: "8px 12px", margin: 0 }}>{t("career.none")}</p>
      )}
    </section>
  );
}

/** Week: a bot friend as a ringer for the next scrim or match (one night, then home) */
export function Ringer({ view, setView }: { view: View; setView: (v: View) => void }) {
  const { t } = useT("botfriends");
  const toast = useToast();
  const q = useBotFriends();
  const send = usePostFriends(view, setView);
  const { run, busy } = useActions();
  const c = view.career;
  const mine = c.players.filter((p) => p.clan === c.clan.id);
  const ringer = mine.find((p) => p.ringer);
  const starters = mine.filter((p) => !p.bench && !p.ringer);
  const short = starters.length < 4;
  const next = c.nights.find((n) => n.state !== "done");
  const open = !!next && (next.kind === "scrim" || next.kind === "match") && next.state === "next";
  const friends = (q.data?.friends ?? []).filter((f) => !mine.some((p) => p.friend === f.id && !p.ringer));
  const [friend, setFriend] = useState("");
  const [sitout, setSitout] = useState("");
  if (!ringer && (!open || !friends.length)) return null;
  const pick = friend || friends[0]?.id || "";
  const out = sitout || (short ? "" : starters[starters.length - 1]?.id ?? "");
  const satOut = ringer?.satOut ? c.players.find((p) => p.id === ringer.satOut) : undefined;
  return (
    <section aria-label={t("career.ringerTitle")}>
      <SectionHead title={t("career.ringerTitle")} note={t("career.ringerNote")} />
      <div className="panel bf-ringer">
        {ringer ? (
          <>
            <p><span className="bf-mark">{t("career.mark")}</span> {t("career.playing", { name: ringer.name })}{satOut ? ` ${t("career.satOut", { name: satOut.name })}` : ""}</p>
            <div className="row">
              <BusyButton className="btn" busy={busy("career:unring")} label={t("career.sendHome")} busyLabel={t("career.sending")} disabled={!open} onClick={() => run("career:unring", () => send({ what: "unring" }), t("career.sending"))} />
            </div>
          </>
        ) : (
          <>
            {short && <p className="career-warn">{t("career.ringerShort")}</p>}
            <div className="bf-ringer-pick">
              <label><span>{t("career.friend")}</span>
                <select aria-label={t("career.friend")} value={pick} onChange={(e) => setFriend(e.target.value)}>
                  {friends.map((f) => <option key={f.id} value={f.id}>{f.card.name}</option>)}
                </select>
              </label>
              {!short && (
                <label><span>{t("career.sitout")}</span>
                  <select aria-label={t("career.sitout")} value={out} onChange={(e) => setSitout(e.target.value)}>
                    {starters.map((p) => <option key={p.id} value={p.id}>{p.name}</option>)}
                  </select>
                </label>
              )}
              <BusyButton className="btn primary" busy={busy("career:ringer")} label={t("career.bring")} busyLabel={t("career.bringing")} disabled={!pick} onClick={() => run("career:ringer", async () => {
                const name = friends.find((f) => f.id === pick)?.card.name ?? "";
                if (await send({ what: "ringer", friend: pick, ...(short ? {} : { sitout: out }) })) toast(t("career.brought", { name }));
              }, t("career.bringing"))} />
            </div>
          </>
        )}
      </div>
    </section>
  );
}
