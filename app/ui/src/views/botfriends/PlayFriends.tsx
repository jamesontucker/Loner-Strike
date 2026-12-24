// Play's bot friends: the Friends row in the start box (who comes, always bring, which team),
// "Who was in your last game" with Add friend, and the note when a friend unfriended you.
import { useState } from "react";
import { useActions } from "../../api";
import { useT } from "../../i18n";
import { useNav } from "../../store";
import { BusyButton, Info, useToast } from "../../ui";
import { failed, useBotFriends, useFriendsPost, when, type BotFriend, type Team } from "./api";
import "./botfriends.css";
import { DocsLink } from "../DocsLink";
import { EditInPeople } from "../tools/people/editLink";

const TEAMS: Team[] = ["with", "against", "random"];

/** The Friends row: a tick per friend (who comes), always bring, the team */
export function FriendsRow({ bots }: { bots: number }) {
  const { t } = useT("botfriends");
  const q = useBotFriends();
  const post = useFriendsPost();
  const toast = useToast();
  const { run, busy } = useActions();
  const [warn, setWarn] = useState(false);
  // folded to "2 coming (up to 8) · Change" unless opened (remembered here, per computer)
  const [open, setOpen] = useState(() => {
    try {
      return localStorage.getItem("ls.botFriendsOpen") === "1";
    } catch {
      return false;
    }
  });
  const fold = (on: boolean) => {
    setOpen(on);
    try {
      localStorage.setItem("ls.botFriendsOpen", on ? "1" : "0");
    } catch {
      /* (folded again next time) */
    }
  };
  const v = q.data;
  if (!v || !Array.isArray(v.friends)) return null;
  const coming = v.friends.filter((f) => f.invited).length;
  const full = coming >= v.maxInvited;
  const change = (f: BotFriend, body: Record<string, unknown>) =>
    run(`botfriends:${f.id}`, async () => {
      const r = await post("update", { id: f.id, ...body });
      if (failed(r)) toast(r.error, true);
    }, t("row.saving"));
  const tick = (f: BotFriend) => {
    if (!f.invited && full) return setWarn(true);
    setWarn(false);
    change(f, { invited: !f.invited });
  };
  return (
    <div className="field bf-row" role="group" aria-labelledby="bf-row-label">
      <span id="bf-row-label">
        {t("row.label")}
        <Info text={t("row.info")} />
        {v.friends.length > 0 && <span className="muted bf-count">{t("row.count", { count: coming, max: v.maxInvited })}</span>}
        {v.friends.length > 0 && (
          <button type="button" className="link inline bf-fold" aria-expanded={open} aria-controls="bf-row-list" onClick={() => fold(!open)}>
            {open ? t("row.hide") : t("row.change")}
          </button>
        )}
      </span>
      {v.friends.length === 0 ? (
        <p className="muted bf-none">{t("row.none")}</p>
      ) : !open ? null : (
        <ul className="bf-list" id="bf-row-list">
          {v.friends.map((f) => {
            const saving = busy(`botfriends:${f.id}`);
            return (
              <li key={f.id} className={`bf-item${f.invited ? " on" : ""}`}>
                <label className="bf-tick">
                  <input type="checkbox" checked={f.invited} disabled={saving} aria-label={t("row.invite", { name: f.card.name })} onChange={() => tick(f)} />
                  <span className="bf-name">{f.card.name}</span>
                  {saving && <span className="spinner" aria-label={t("row.saving")} />}
                </label>
                <label className="bf-always" title={t("row.alwaysInfo")}>
                  <input type="checkbox" checked={f.always} disabled={saving || (!f.invited && full)} onChange={() => change(f, { always: !f.always })} />
                  <span>{t("row.always")}</span>
                </label>
                <select className="bf-team" aria-label={t("row.team", { name: f.card.name })} value={f.team} disabled={saving} onChange={(e) => change(f, { team: e.target.value })}>
                  {TEAMS.map((x) => <option key={x} value={x}>{t(`row.teams.${x}`)}</option>)}
                </select>
              </li>
            );
          })}
        </ul>
      )}
      {open && (warn || full) && v.friends.length > v.maxInvited && <p className={warn ? "bf-warn" : "muted bf-small"} role={warn ? "alert" : undefined}>{t("row.max")}</p>}
      {/* (more friends ticked than the bot count: said folded or open, as a warning, so nobody
          wonders where the rest went; the bot count is the most that come, friends first) */}
      {coming > bots ? (
        <p className="bf-warn" role="status" data-testid="bf-over">{t("row.countOver", { bots })}</p>
      ) : open && coming > 0 && (
        <p className="muted bf-small">{t("row.countNote", { bots, friends: coming, rest: bots - coming })}</p>
      )}
      {(open || v.friends.length === 0) && <button type="button" className="link inline bf-manage" onClick={() => {
        try {
          sessionStorage.setItem("ls.people.tab", "friends");
        } catch {
          /* (the Kinds tab then) */
        }
        useNav.getState().go("tools", "people");
      }}>{t("row.manage")}</button>}
    </div>
  );
}

/** A friend who unfriended you: said once, dismissable */
export function UnfriendNote() {
  const { t } = useT("botfriends");
  const q = useBotFriends();
  const post = useFriendsPost();
  const { run, busy } = useActions();
  const notes = q.data?.notes ?? [];
  if (!notes.length) return null;
  return (
    <div className="bf-unfriend" role="status">
      <div>
        {notes.map((n) => <p key={`${n.name}-${n.at}`}>{t(`unfriend.${n.reason === "insult" ? "insult" : "tk"}`, { name: n.name })}</p>)}
      </div>
      <BusyButton className="btn" busy={busy("botfriends:dismiss")} label={t("unfriend.dismiss")} busyLabel={t("row.saving")} onClick={() => run("botfriends:dismiss", () => post("update", { dismiss: true }), t("row.saving"))} />
    </div>
  );
}

function likes(rel: number) {
  return rel >= 2 ? "high" : rel <= -1 ? "low" : "mid";
}

/** Who was in your last game (gm_people's last_game.ini), with Add friend per bot */
export function LastGamePanel() {
  const { t } = useT("botfriends");
  const q = useBotFriends();
  const post = useFriendsPost();
  const toast = useToast();
  const { run, busy } = useActions();
  const v = q.data;
  const g = v?.last;
  const bots = g?.players.filter((p) => p.bot) ?? [];
  if (!v || !g || !bots.length) return null;
  const full = v.friends.length >= v.max;
  const add = (name: string) =>
    run(`botfriends:add:${name}`, async () => {
      const r = await post("add", { from_last: name });
      if (failed(r)) toast(r.error, true);
      else toast(t("last.added", { name }));
    }, t("last.adding"));
  return (
    <section className="bf-last">
      <div className="section-title">
        <h2>{t("last.title")}</h2>
        <span className="muted small-note">{t("last.note", { map: g.map, when: when(g.when) })}</span>
        <DocsLink to="bot-friends" what={t("last.title")} />
      </div>
      <ul className="bf-last-list">
        {bots.map((p) => {
          const isFriend = p.friend || v.friends.some((f) => f.card.name.toLowerCase() === p.name.toLowerCase());
          return (
            <li key={p.name} className="panel bf-last-item">
              <div className="bf-last-who">
                <b>{p.name}</b>
                <span className="muted">{t("last.kd", { kills: p.kills, deaths: p.deaths })}</span>
                <span className={`bf-likes ${likes(p.rel)}`}>{t(`last.likes.${likes(p.rel)}`)}</span>
                {/* (who they are: Bot people's editor on them; a friend is who their card says) */}
                {!isFriend && <EditInPeople name={p.name} />}
              </div>
              {isFriend ? (
                <span className="bf-mark">{t("last.isFriend")}</span>
              ) : (
                <BusyButton className="btn" busy={busy(`botfriends:add:${p.name}`)} label={t("last.add")} busyLabel={t("last.adding")} disabled={full} title={full ? t("last.full") : undefined} onClick={() => add(p.name)} />
              )}
            </li>
          );
        })}
      </ul>
      {full && <p className="muted bf-small">{t("last.full")}</p>}
    </section>
  );
}
