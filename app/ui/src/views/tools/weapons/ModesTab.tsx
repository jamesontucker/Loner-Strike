// Which custom weapons each mode offers, at what price, to which side, and how (bought from the
// weapons menu, given at every spawn, or not at all): <mode>.weapons.ini beside the mode's other
// files. A weapon is on only in the modes that list it: the tab shows what's on, and Add weapons… picks
// from the rest.

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useRef, useState } from "react";
import { useDirty, useSaveOnQuit } from "../../../store";
import { BusyButton, useConfirm, useToast } from "../../../ui";
import { Loading } from "../common";
import { errorText, useBusy } from "../common/api";
import { DraftBanner, discardDraft, draftText, mayLeave, useDraft } from "../common/drafts";
import { keepInGraph } from "../common/modeGraph";
import { PickSheet } from "../common/PickSheet";
import { Tune } from "./WeaponModes";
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
  const [adding, setAdding] = useState(false);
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
  // what's really on
  const rows = weapons.filter((w) => offerOf(w.name) && offerOf(w.name)!.give !== "off");
  const save = () =>
    run(tx("busy.saving"), async () => {
      const r = await saveModeOffers(m.id, offers, !offers.length);
      if (r.error) return toast(serverText(r), true), false;
      // (a mode made in Game Mode Studio: its graph has the list too)
      const kept = await keepInGraph(m.id, { weapons: offers.length ? offers : null });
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
                  <span className="muted">{x.offers.some((o) => o.give !== "off") ? tx("modes.offers", { count: x.offers.filter((o) => o.give !== "off").length }) : tx("modes.offersNone")}</span>
                </span>
              </button>
            </li>
          ))}
        </ul>
      </aside>
      <section className="panel ws-modes-main" aria-label={modeName({ id: m.id, name: m.name })}>
        <h3>{modeName({ id: m.id, name: m.name })}</h3>
        <p className="cs-note">{!weapons.length ? tx("modes.noWeapons") : rows.length ? tx("modes.how") : tx("modes.nothing")}</p>
        {rows.length > 0 && (
          <div className="ws-offers-wrap">
            <table className="ws-offers">
              <tbody>
                {rows.map((w) => (
                  <tr key={w.name}>
                    <td>
                      <strong>{w.display}</strong>
                    </td>
                    <td>
                      <Tune o={offerOf(w.name)!} cost={w.cost} name={w.display} onChange={(o) => setOffers(offers.map((x) => (x.weapon === w.name ? o : x)))} />
                    </td>
                    <td>
                      <button type="button" className="btn small" aria-label={tx("modes.takeOut", { name: w.display })} title={tx("modes.takeOut", { name: w.display })} onClick={() => setOffers(offers.filter((x) => x.weapon !== w.name))}>
                        ×
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
        {weapons.length > 0 && (
          <button type="button" className={`btn${rows.length || dirty ? "" : " primary"} ws-add`} onClick={() => setAdding(true)}>
            {tx("modes.add")}
          </button>
        )}
        {adding && (
          <PickSheet
            title={tx("modes.addTo", { mode: modeName({ id: m.id, name: m.name }) })}
            items={weapons.map((w) => ({ id: w.name, name: w.display, note: `$${w.cost}` }))}
            start={rows.map((w) => w.name)}
            empty={tx("modes.noWeapons")}
            busyLabel={tx("busy.saving")}
            saveLabel={tx("modes.addOk")}
            onSave={async (picked) => {
              // (into the list being edited: the tab's own Save keeps it)
              setOffers([...offers.filter((o) => picked.includes(o.weapon) && o.give !== "off"), ...picked.filter((n) => !rows.some((w) => w.name === n)).map((n) => ({ weapon: n, price: null, team: null, give: "buy" }))]);
              return true;
            }}
            onClose={() => setAdding(false)}
          />
        )}
        <div className="row">
          <BusyButton className="btn primary" busy={working === tx("busy.saving")} disabled={!!working || !dirty} label={tx("save")} busyLabel={tx("busy.saving")} onClick={() => void save()} />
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
