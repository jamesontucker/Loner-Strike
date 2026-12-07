// Which custom weapons each mode offers, at what price, to which side, and how (bought from the
// weapons menu, given at every spawn, or not at all): <mode>.weapons.ini beside the mode's other
// files. A mode without its own list offers every weapon at its own price and side, except the
// modes whose point is one stock weapon (knife, grenades, one-gun modes), which offer none.

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useRef, useState } from "react";
import { useDirty, useSaveOnQuit } from "../../../store";
import { BusyButton, useConfirm, useToast } from "../../../ui";
import { Loading } from "../common";
import { errorText, useBusy } from "../common/api";
import { DraftBanner, discardDraft, draftText, mayLeave, useDraft } from "../common/drafts";
import { keepInGraph } from "../common/modeGraph";
import { modesStatus, saveModeOffers, type Offer } from "./weaponsApi";
import { modeName } from "../../../gameText";
import { serverText, tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "weapons");

export function ModesTab({ game }: { game: string }) {
  const toast = useToast();
  const ask = useConfirm();
  const qc = useQueryClient();
  const { working, run } = useBusy();
  const q = useQuery({ queryKey: ["tools", "weapons", "modes"], queryFn: ({ signal }) => modesStatus(signal) });
  const [mode, setMode] = useState<string>("");
  const [offers, setOffers] = useState<Offer[] | null>(null);
  // (the mode the list being edited is of: while another comes up, the old one's list isn't its edit)
  const [at, setAt] = useState("");
  const recovered = useRef<{ mode: string; list: Offer[] } | null>(null);
  const m = q.data?.modes.find((x) => x.id === mode) ?? q.data?.modes[0];
  useEffect(() => {
    if (!m) return;
    // (a recovered list, once its mode is on show)
    const back = recovered.current?.mode === m.id ? recovered.current.list : null;
    recovered.current = null;
    setAt(m.id);
    setOffers(back ?? JSON.parse(JSON.stringify(m.offers)));
  }, [m?.id, q.data]); // eslint-disable-line react-hooks/exhaustive-deps
  // unsaved edits: asked about on the way out (QuitGuard), with a recovery copy (common/drafts.tsx)
  const dirty = !!m && at === m.id && !!offers && JSON.stringify(offers) !== JSON.stringify(m.offers);
  const saveNow = useRef<() => Promise<boolean>>(async () => true);
  useDirty("weapon-modes", dirty);
  useSaveOnQuit("weapon-modes", () => saveNow.current(), () => void discardDraft("weapon-modes"));
  useDraft("weapon-modes", dirty, () => (m && offers ? { name: modeName({ id: m.id, name: m.name }), data: { game, mode: m.id, list: offers } } : null));

  if (q.isPending) return <Loading text={tx("modes.reading")} />;
  if (q.isError) return <p className="cs-error">{errorText(q.error, tx("couldntRead"))}</p>;
  const data = q.data!;
  if (!m || !offers) return <p className="muted">{tx("modes.none")}</p>;
  const weapons = data.weapons;
  const offerOf = (name: string) => offers.find((o) => o.weapon === name);
  const setOffer = (name: string, patch: Partial<Offer> | null) => {
    const has = offerOf(name);
    if (patch === null) return setOffers(offers.filter((o) => o.weapon !== name));
    setOffers(has ? offers.map((o) => (o.weapon === name ? { ...o, ...patch } : o)) : [...offers, { weapon: name, price: null, team: null, give: "buy", ...patch }]);
  };
  const save = (reset = false) =>
    run(reset ? tx("modes.resetting") : tx("busy.saving"), async () => {
      const r = await saveModeOffers(m.id, offers, reset);
      if (r.error) return toast(serverText(r), true), false;
      // (a mode made in Game Mode Studio: its graph has the list too)
      const kept = await keepInGraph(m.id, { weapons: reset || !offers.length ? null : offers });
      if (kept) toast(kept, true);
      else toast(r.message ? serverText(r, "message") : tx("saved"));
      if (r.status) qc.setQueryData(["tools", "weapons", "modes"], r.status);
      return true;
    });

  saveNow.current = async () => !!(await save());

  return (
    <>
    <DraftBanner<{ game?: string; mode?: string; list?: Offer[] }>
      tool="weapon-modes"
      hidden={dirty}
      onRecover={(b) => {
        if (b.game !== game) return toast(draftText("otherGame", { game: b.game ?? "" }), true);
        if (!b.list || !data.modes.some((x) => x.id === b.mode)) return;
        if (b.mode === m.id) return setOffers(b.list);
        recovered.current = { mode: b.mode!, list: b.list };
        setMode(b.mode!);
      }}
    />
    <div className="ws-modes">
      <aside className="panel cs-list" aria-label={tx("modes.list")}>
        <ul role="listbox" aria-label={tx("modes.list")}>
          {data.modes.map((x) => (
            <li key={x.id}>
              <button type="button" role="option" aria-selected={x.id === m.id} className={`cs-item${x.id === m.id ? " on" : ""}`} onClick={() => x.id !== m.id && void mayLeave("weapon-modes", ask).then((ok) => ok && setMode(x.id))}>
                <span className="cs-item-name">
                  <strong>{modeName({ id: x.id, name: x.name })}</strong>
                  <span className="muted">{tx("modes.offers", { count: x.offers.filter((o) => o.give !== "off").length })}</span>
                </span>
                {x.own && <span className="cs-tag own">{tx("modes.ownList")}</span>}
              </button>
            </li>
          ))}
        </ul>
      </aside>
      <section className="panel ws-modes-main" aria-label={modeName({ id: m.id, name: m.name })}>
        <h3>{modeName({ id: m.id, name: m.name })}</h3>
        <p className="cs-note">{m.own ? tx("modes.ownNote") : m.noDefault ? tx("modes.noDefaultNote") : tx("modes.defaultNote")}</p>
        {weapons.length === 0 ? (
          <p className="muted">{tx("modes.noWeapons")}</p>
        ) : (
          <div className="ws-offers-wrap">
          <table className="ws-offers">
            <thead>
              <tr>
                <th>{tx("modes.weapon")}</th>
                <th>{tx("modes.how")}</th>
                <th>{tx("modes.price")}</th>
                <th>{tx("modes.side")}</th>
              </tr>
            </thead>
            <tbody>
              {weapons.map((w) => {
                const o = offerOf(w.name);
                const give = o?.give ?? "off";
                return (
                  <tr key={w.name}>
                    <td>
                      <strong>{w.display}</strong> <span className="muted mono">{w.name}</span>
                    </td>
                    <td>
                      <select value={give} aria-label={tx("modes.howFor", { name: w.display })} onChange={(e) => setOffer(w.name, e.target.value === "off" ? null : { give: e.target.value })}>
                        <option value="off">{tx("give.off")}</option>
                        <option value="buy">{tx("give.buy")}</option>
                        <option value="spawn">{tx("give.spawn")}</option>
                      </select>
                    </td>
                    <td>
                      <input className="search cs-numbox" type="number" min={0} max={16000} step={50} disabled={!o} placeholder={String(w.cost)} aria-label={tx("modes.priceFor", { name: w.display })} value={o?.price ?? ""} onChange={(e) => setOffer(w.name, { price: e.target.value === "" ? null : Math.max(0, Math.min(16000, Math.round(Number(e.target.value)))) })} />
                    </td>
                    <td>
                      <select value={o?.team ?? ""} disabled={!o} aria-label={tx("modes.sideFor", { name: w.display })} onChange={(e) => setOffer(w.name, { team: e.target.value || null })}>
                        <option value="">{tx("modes.ownSide", { side: tx(`team.${w.team}`) })}</option>
                        <option value="any">{tx("team.any")}</option>
                        <option value="t">{tx("team.t")}</option>
                        <option value="ct">{tx("team.ct")}</option>
                      </select>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
          </div>
        )}
        <div className="row">
          <BusyButton className="btn primary" busy={working === tx("busy.saving")} disabled={!!working || !dirty} label={tx("save")} busyLabel={tx("busy.saving")} onClick={() => void save()} />
          {m.own && <BusyButton className="btn" busy={working === tx("modes.resetting")} disabled={!!working} label={tx("modes.reset")} busyLabel={tx("modes.resetting")} onClick={() => void save(true)} />}
          {dirty && (
            <button type="button" className="btn" onClick={() => setOffers(JSON.parse(JSON.stringify(m.offers)))}>
              {tx("undo")}
            </button>
          )}
        </div>
      </section>
    </div>
    </>
  );
}
