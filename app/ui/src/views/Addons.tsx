import { tr } from "../i18n";
import { addonDesc, addonName } from "../gameText";
import { targetKey, useActions } from "../api";
import { useNav } from "../store";
import type { Online } from "../types";
import { Banner, BusyButton, SectionHead, Segmented, Switch, useCommand } from "../ui";
import { savedNoteNow, usePending, WithSaved, type Saved } from "./Settings";
import { SourceBadge } from "./tools/community/chip";

/** Add-ons with their switch on Sounds instead (one switch for each, in one place). */
const ON_SOUNDS = ["quakesounds", "roundmusic"];

/** Add-ons: switched in the game live, or with no game for the next one. */
export function Addons({ data, refresh }: { data: Online | null; refresh: () => void }) {
  if (data) return <AddonsPage data={data} refresh={refresh} />;
  return <WithSaved title={tr("misc:addons.title")}>{(d, saved) => <AddonsPage data={d} refresh={refresh} saved={saved} />}</WithSaved>;
}

function AddonsPage({ data, refresh, saved }: { data: Online; refresh: () => void; saved?: Saved }) {
  const run = useCommand(refresh);
  const go = useNav((s) => s.go);
  const { run: once, busy: busyKey } = useActions();
  const key = (what: string) => `addons:${targetKey()}:${saved ? "saved:" : ""}${what}`;
  const busy = (what: string) => busyKey(key(what));
  // what was just picked shows until the game reports it
  const pending = usePending();
  // (no game: the same change goes into the next game's files)
  const send = (k: string, v: string, command: string, args: string[], label: string) => once(key(k), async () => {
    pending.set(k, v);
    const [id, a, b] = args;
    const ok = saved ? await saved.addon(command === "gm_addon" ? { id, on: a === "1" } : { id, cvar: a, value: b }) : await run(command, args, true);
    if (!ok) pending.clear(k);
  }, label);
  const needsRestart = !saved && data.addons.some((a) => a.on !== a.loaded);
  return (
    <div className="stack">
      <div>
        <SectionHead docs="mods-and-sounds" title={tr("misc:addons.title")} note={saved ? `${tr("misc:addons.everyMode")} ${savedNoteNow()}` : tr("misc:addons.note")} />
        {needsRestart && (
          <Banner action={<BusyButton className="btn primary" busy={busy("restartmap")} label={tr("misc:addons.restartMap")} busyLabel={tr("misc:addons.restarting")} onClick={() => once(key("restartmap"), () => run("gm_restartmap"), tr("misc:addons.restartingMap"))} />}>
            {tr("misc:addons.restartToApply")}
          </Banner>
        )}
      </div>
      {!data.addons.length && (
        <div className="panel">
          <p className="muted">{tr("misc:addons.none")}</p>
          <div className="row"><button className="btn primary" onClick={() => go("mods")}>{tr("misc:addons.openMods")}</button></div>
        </div>
      )}
      <div className="addons">
        {data.addons.map((a) => {
          const sets = data.addonsets.filter((s) => s.addon === a.id);
          const on = pending.value(`addon:${a.id}`, a.on ? "1" : "0") === "1";
          const onSounds = ON_SOUNDS.includes(a.id);
          const name = addonName(a);
          return (
            <div className="addon" key={a.id}>
              <div className="addon-head">
                <div>
                  <h3>{name} <SourceBadge s={{ kind: "builtin", label: tr("misc:addons.builtIn"), title: tr("misc:addons.builtInTitle") }} /></h3>
                  <p>
                    {addonDesc(a)}
                    {a.on !== a.loaded && <span className="muted"> · {tr("misc:addons.afterRestart")}</span>}
                    {/* (said with the description, so the button sits where the other cards' switches do) */}
                    {onSounds && <span className="muted"> · {a.on ? tr("misc:addons.onInSounds") : tr("misc:addons.offInSounds")}</span>}
                  </p>
                </div>
                {onSounds ? (
                  <button className="btn" onClick={() => go("sounds")}>{tr("misc:addons.openSounds")}</button>
                ) : (
                  <Switch on={on} label={name} disabled={busy(`addon:${a.id}`)} onChange={(v) => send(`addon:${a.id}`, v ? "1" : "0", "gm_addon", [a.id, v ? "1" : "0"], tr(v ? "misc:addons.turningOn" : "misc:addons.turningOff", { name }))} />
                )}
              </div>
              {sets.length > 0 && (
                <div className="settings">
                  {sets.map((s) => (
                    <div className="setting" key={s.cvar}>
                      <div className="name">{s.name}</div>
                      <Segmented
                        label={s.name}
                        values={s.values}
                        labels={s.labels}
                        current={pending.value(`set:${a.id}:${s.cvar}`, s.value)}
                        disabled={busy(`set:${a.id}:${s.cvar}`)}
                        onPick={(v) => send(`set:${a.id}:${s.cvar}`, v, "gm_addonset", [a.id, s.cvar, v], tr("misc:addons.changingName", { name: s.name }))}
                      />
                    </div>
                  ))}
                </div>
              )}
            </div>
          );
        })}
      </div>
    </div>
  );
}
