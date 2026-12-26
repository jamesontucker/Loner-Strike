// The People page's bot friends: the list (remove, export .lsplayer), import, and Make a friend
// (a card like Career's custom player, with a kind of person and a few traits).
import { useState } from "react";
import { useActions } from "../../api";
import { serverText, tr, useT } from "../../i18n";
import { BusyButton, Info, SexPick, useConfirm, useToast } from "../../ui";
import { NumBox } from "../../numberSlider";
import { BUDGET, exportCard, failed, fileName, GUNS, POSITIONS, saveFile, SKILLS, useBotFriends, useFriendsPost, when, type BotFriend, type Card } from "./api";
import { archLabel, TRAIT_WORDS, word } from "../tools/people/words";
import "./botfriends.css";
import { MemoryLink } from "../botmemory/MemoryLink";
import { RemembersYou } from "../botmemory/Detail";
import { FitVoicePick } from "../career/more/VoicePick";

/** the traits the form offers (gm_people's names and values) */
const FORM_TRAITS = ["warmth", "temper", "talk", "humor"];

type Catalog = { traits: { key: string; values: string[] }[] };

function FileButton({ label, busyLabel, busy, disabled, onText }: { label: string; busyLabel: string; busy: boolean; disabled?: boolean; onText: (text: string) => void }) {
  return (
    <label className={`btn${disabled || busy ? " disabled" : ""}`} aria-disabled={disabled || busy} aria-busy={busy}>
      {busy ? <><span className="spinner" aria-hidden="true" />{busyLabel}</> : label}
      <input type="file" accept=".lsplayer,.json" hidden disabled={disabled || busy} onChange={async (e) => {
        const f = e.target.files?.[0];
        e.target.value = "";
        if (f) onText(await f.text());
      }} />
    </label>
  );
}

function FriendCard({ f }: { f: BotFriend }) {
  const { t } = useT("botfriends");
  const ask = useConfirm();
  const toast = useToast();
  const post = useFriendsPost();
  const { run, busy } = useActions();
  const h = f.history ?? { games: 0, last: 0 };
  const remove = async () => {
    if (!(await ask(t("people.removeAsk", { name: f.card.name }), { ok: t("people.remove"), danger: true }))) return;
    await run(`botfriends:remove:${f.id}`, async () => {
      const r = await post("remove", { id: f.id });
      if (failed(r)) toast(r.error, true);
      else toast(t("people.removed", { name: f.card.name }));
    }, t("people.removing"));
  };
  const setMic = (mic: string) =>
    run(`botfriends:mic:${f.id}`, async () => {
      const r = await post("update", { id: f.id, mic });
      if (failed(r)) toast(r.error, true);
    }, t("row.saving"));
  const setGender = (gender: string) =>
    run(`botfriends:gender:${f.id}`, async () => {
      const r = await post("update", { id: f.id, gender });
      if (failed(r)) toast(r.error, true);
      // (a voice is a man's or a woman's: the app set it back to Automatic)
      else if (f.card.voice && gender !== (f.card.gender ?? "")) toast(tr("looks:named.voiceReset"));
    }, t("row.saving"));
  const setVoice = (voice: string) =>
    run(`botfriends:voice:${f.id}`, async () => {
      const r = await post("update", { id: f.id, voice });
      if (failed(r)) toast(r.error, true);
    }, t("row.saving"));
  const doExport = () =>
    run(`botfriends:export:${f.id}`, async () => {
      const r = await exportCard(f.id);
      if (!r.file) return toast(r.error ?? "", true);
      saveFile(fileName(f.card.name), r.file);
    });
  return (
    <li className="panel bf-card" aria-label={f.card.name}>
      <div className="bf-card-top">
        <h4>{f.card.name}</h4>
        <span className="muted">{t(`kinds.${f.kind}`)}</span>
      </div>
      <p className="muted">{t(`pos.${f.card.pos}`)} · {f.card.gun}{f.card.arch ? ` · ${archLabel(f.card.arch)}` : ""}</p>
      <div className="bf-stats">
        {[...SKILLS, "aggression" as const].map((k) => <span key={k}>{t(`stats.${k}`)} <b>{f.card.stats[k]}</b></span>)}
      </div>
      <p className="muted">{h.games ? t("people.history", { games: h.games, when: when(h.last) }) : t("people.historyNone")}</p>
      {/* (what this friend remembers about you, opened here: Bots › Memory has every bot's) */}
      <RemembersYou name={f.card.name} />
      <label className="muted bf-mic" data-friend="sex">
        {tr("common:sexPick.label")}: <Info text={tr("common:sexPick.helpFriend")} />{" "}
        <SexPick value={f.card.gender ?? ""} disabled={busy(`botfriends:gender:${f.id}`)} onChange={(v) => setGender(v)} />
        {busy(`botfriends:gender:${f.id}`) && (
          <>
            {" "}
            <span className="spinner" aria-hidden="true" />
            {t("row.saving")}
          </>
        )}
      </label>
      <div className="bf-mic" data-friend="voice">
        <FitVoicePick name={f.card.name} sex={f.card.gender ?? ""} age={f.card.age} ageWord={/(?:^|\s)age=(\w+)/.exec(f.card.traits ?? "")?.[1] ?? String(f.card.age ?? "")} value={f.card.voice ?? ""} busy={busy(`botfriends:voice:${f.id}`)} onPick={setVoice} />
      </div>
      {f.micHabit && (
        <label className="muted bf-mic" data-mic>
          {t("people.mic")} <Info text={t("people.micInfo")} />{" "}
          <select value={f.card.mic || "auto"} disabled={busy(`botfriends:mic:${f.id}`)} aria-busy={busy(`botfriends:mic:${f.id}`) || undefined} onChange={(e) => setMic(e.target.value)}>
            <option value="auto">{f.card.mic ? t("people.micAutoPlain") : t("people.micAuto", { habit: t(`people.mics.${f.micHabit}`) })}</option>
            {(["loves", "sometimes", "rarely"] as const).map((m) => (
              <option key={m} value={m}>
                {t(`people.mics.${m}`)}
              </option>
            ))}
          </select>
          {busy(`botfriends:mic:${f.id}`) && (
            <>
              {" "}
              <span className="spinner" aria-hidden="true" />
              {t("row.saving")}
            </>
          )}
        </label>
      )}
      <div className="row">
        <BusyButton className="btn" busy={busy(`botfriends:export:${f.id}`)} label={t("people.export")} busyLabel={t("row.saving")} onClick={doExport} />
        <BusyButton className="btn danger" busy={busy(`botfriends:remove:${f.id}`)} label={t("people.remove")} busyLabel={t("people.removing")} onClick={remove} />
      </div>
    </li>
  );
}

/** Make a friend: name, made up or after a real player (the rule shown), the kind of person, a
 *  few traits, position, gun and stats within the budget */
function MakeFriend({ archetypes, catalog, onDone }: { archetypes: string[]; catalog?: Catalog; onDone: () => void }) {
  const { t } = useT("botfriends");
  const toast = useToast();
  const post = useFriendsPost();
  const { run, busy } = useActions();
  const [name, setName] = useState("");
  const [kind, setKind] = useState<"made" | "real">("made");
  const [arch, setArch] = useState("");
  const [traits, setTraits] = useState<Record<string, string>>({});
  const [pos, setPos] = useState("entry");
  const [gun, setGun] = useState("ak47");
  const [gender, setGender] = useState("");
  const [stats, setStats] = useState({ aim: 68, reflexes: 68, nerve: 68, teamwork: 68, utility: 68, aggression: 50 });
  const used = SKILLS.reduce((n, k) => n + stats[k], 0);
  const left = BUDGET - used;
  const ok = name.trim().length >= 2 && left >= 0;
  const traitList = (catalog?.traits ?? []).filter((x) => FORM_TRAITS.includes(x.key));
  const card = (): Card => ({
    format: "lsplayer", version: 1, name: name.trim(), country: "", age: 20, pos, gun, bio: "", pitch: 100, gender, arch,
    traits: Object.entries(traits).filter(([, v]) => v).map(([k, v]) => `${k}=${v}`).join(" "),
    stats,
  });
  const add = () =>
    run("botfriends:make", async () => {
      const r = await post("add", { card: card(), kind });
      if (failed(r)) return toast(r.error, true);
      toast(t("make.added", { name: name.trim() }));
      onDone();
    }, t("make.adding"));
  return (
    <section className="panel bf-make" aria-label={t("make.title")}>
      <h3>{t("make.title")}</h3>
      <p className="muted">{t("make.note", { budget: BUDGET })}</p>
      <div className="bf-make-grid">
        <label><span>{t("make.name")}</span><input aria-label={t("make.name")} value={name} maxLength={24} onChange={(e) => setName(e.target.value)} /></label>
        <label><span>{t("make.kind")}</span>
          <select aria-label={t("make.kind")} value={kind} onChange={(e) => setKind(e.target.value as "made" | "real")}>
            <option value="made">{t("make.kindMade")}</option>
            <option value="real">{t("make.kindReal")}</option>
          </select>
        </label>
        <label><span>{t("make.arch")}</span>
          <select aria-label={t("make.arch")} value={arch} onChange={(e) => setArch(e.target.value)}>
            <option value="">{t("make.archNone")}</option>
            {archetypes.map((a) => <option key={a} value={a}>{archLabel(a)}</option>)}
          </select>
        </label>
        <label><span>{t("make.pos")}</span>
          <select aria-label={t("make.pos")} value={pos} onChange={(e) => { const p = e.target.value; setPos(p); setGun(p === "awp" ? "awp" : gun === "awp" ? "ak47" : gun); }}>
            {POSITIONS.map((x) => <option key={x} value={x}>{t(`pos.${x}`)}</option>)}
          </select>
        </label>
        <label><span>{t("make.gun")}</span>
          <select aria-label={t("make.gun")} value={gun} onChange={(e) => setGun(e.target.value)}>{GUNS.map((g) => <option key={g} value={g}>{g}</option>)}</select>
        </label>
        <label data-make="sex"><span>{tr("common:sexPick.label")}</span>
          <SexPick value={gender} onChange={setGender} />
        </label>
      </div>
      <p className="muted bf-sex-help"><b>{tr("common:sexPick.label")}:</b> {tr("common:sexPick.helpFriend")}</p>
      {kind === "real" && <p className="bf-rule" role="note">{t("make.realRule")}</p>}
      {traitList.length > 0 && (
        <fieldset className="bf-make-traits" style={{ border: 0, padding: 0, margin: 0 }}>
          <legend className="muted" style={{ padding: 0, marginBottom: 4 }}>{t("make.traits")}</legend>
          {traitList.map((x) => (
            <label key={x.key}><span>{TRAIT_WORDS()[x.key]?.label ?? x.key}</span>
              <select aria-label={TRAIT_WORDS()[x.key]?.label ?? x.key} value={traits[x.key] ?? ""} onChange={(e) => setTraits({ ...traits, [x.key]: e.target.value })}>
                <option value="">{t("make.traitAny")}</option>
                {x.values.map((v) => <option key={v} value={v}>{word(v, x.key)}</option>)}
              </select>
            </label>
          ))}
        </fieldset>
      )}
      <div className="bf-make-stats">
        {[...SKILLS, "aggression" as const].map((k) => (
          <label key={k} className="bf-make-stat">
            <span>{t(`stats.${k}`)}</span>
            <input type="range" aria-label={t(`stats.${k}`)} min={k === "aggression" ? 0 : 20} max={k === "aggression" ? 100 : 95} value={stats[k]} onChange={(e) => setStats({ ...stats, [k]: Number(e.target.value) })} />
            <b><NumBox value={stats[k]} min={k === "aggression" ? 0 : 20} max={k === "aggression" ? 100 : 95} label={t(`stats.${k}`)} onChange={(n) => setStats({ ...stats, [k]: n })} /></b>
          </label>
        ))}
      </div>
      <p className={left < 0 ? "bf-over" : "muted"}>{left < 0 ? t("make.over", { count: -left }) : t("make.left", { count: left })}</p>
      <div className="row">
        <BusyButton className="btn primary" busy={busy("botfriends:make")} label={t("make.add")} busyLabel={t("make.adding")} disabled={!ok} onClick={add} />
        <button type="button" className="btn" onClick={onDone}>{t("make.cancel")}</button>
      </div>
    </section>
  );
}

/** The People page's Bot friends tab */
export function PeopleFriends({ archetypes, catalog }: { archetypes: string[]; catalog?: Catalog }) {
  const { t } = useT("botfriends");
  const q = useBotFriends();
  const post = useFriendsPost();
  const toast = useToast();
  const { run, busy } = useActions();
  const [making, setMaking] = useState(false);
  const v = q.data;
  if (!v && !q.isError) return <p className="muted" aria-live="polite"><span className="spinner" aria-hidden="true" />{t("people.loading")}</p>;
  // (no answer, or one without the list: an app error says what it was, and Retry asks again)
  if (!v || !Array.isArray(v.friends)) {
    const why = (v && serverText(v)) || t("errors.unreachable");
    return (
      <p className="muted" role="alert">
        {why}{" "}
        <BusyButton className="btn small" busy={q.isFetching} label={tr("common:retry")} busyLabel={t("people.loading")} onClick={() => void q.refetch()} />
      </p>
    );
  }
  const full = v.friends.length >= v.max;
  const doImport = (text: string) =>
    run("botfriends:import", async () => {
      const r = await post("import", { text });
      if (failed(r)) return toast(r.error, true);
      const added = r.friends.find((f) => f.id === r.done);
      toast(t("people.imported", { name: added?.card.name ?? "" }));
    }, t("people.importing"));
  return (
    <div className="bf-people">
      <div className="bf-people-head">
        <div>
          <h2 style={{ margin: 0 }}>{t("people.title")}</h2>
          <p className="muted" style={{ margin: "4px 0 0" }}>{t("people.note", { count: v.friends.length, max: v.max })}</p>
          <MemoryLink label={tr("botmemory:friendsLink")} />
        </div>
        <div className="row">
          <FileButton label={t("people.import")} busyLabel={t("people.importing")} busy={busy("botfriends:import")} disabled={full} onText={doImport} />
          <button type="button" className="btn primary" disabled={full || making} onClick={() => setMaking(true)}>{t("people.make")}</button>
        </div>
      </div>
      {full && <p className="muted">{t("people.full")}</p>}
      {making && <MakeFriend archetypes={archetypes} catalog={catalog} onDone={() => setMaking(false)} />}
      {v.friends.length ? (
        <ul className="bf-cards">{v.friends.map((f) => <FriendCard key={f.id} f={f} />)}</ul>
      ) : (
        <p className="panel muted" style={{ padding: "10px 12px", margin: 0 }}>{t("people.empty")}</p>
      )}
    </div>
  );
}
