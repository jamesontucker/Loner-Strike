// Look: the name players see and who they look like, from pictures of the game's player models.

import { useQuery } from "@tanstack/react-query";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { CreditLine, ImportBar, ProjectFilesGroup, useAssetImport, useFocusRefresh, type AssetCredit } from "../common/AssetImport";
import { matches, searchWords } from "../common/search";
import { ModelPicker } from "../creatures/Pickers";
import { listModels } from "../creatures/creaturesApi";
import { SoundField } from "../weapons/WeaponForm";
import { modelName, modelPath, STOCK_CT, STOCK_T } from "./classesApi";
import { Block, More, Problems } from "./parts";
import { Portrait } from "./portraits";
import type { TabProps } from "./Editor";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "classes");

/** The game's own, by the names its team menu has. */
const KNOWN: Record<string, string> = { terror: "Phoenix", leet: "Elite Crew", arctic: "Arctic Avengers", guerilla: "Guerilla", urban: "SEAL Team 6", gsg9: "GSG-9", sas: "SAS", gign: "GIGN", vip: "VIP", militia: "Militia", spetsnaz: "Spetsnaz" };
/** how many pictures before "Show all" */
const FIRST = 11;

function PlayerModel({ value, label, onChange }: { value: string; label: string; onChange: (v: string) => void }) {
  return (
    <div role="group" aria-label={label}>
      <ModelPicker single emptyLabel={tx("model.same")} clearLabel={tx("model.clear")} value={modelPath(value)} onChange={(p) => onChange(modelName(p))} />
    </div>
  );
}

export function LookTab({ c, set, p, limits, fresh, readOnly }: TabProps & { /** just made: the name is ready to be typed */ fresh: boolean }) {
  const name = useRef<HTMLInputElement>(null);
  useEffect(() => {
    if (!fresh) return;
    name.current?.focus({ preventScroll: true });
    name.current?.select();
  }, [fresh]);
  const models = useQuery({ queryKey: ["tools", "creatures", "models"], queryFn: ({ signal }) => listModels(signal).then((r) => r.models), staleTime: 60_000 });
  const [q, setQ] = useState("");
  const [all, setAll] = useState(false);
  const [credit, setCredit] = useState<AssetCredit | undefined>(undefined);
  const rescan = useCallback(() => void models.refetch(), [models]);
  useFocusRefresh(rescan);
  const imp = useAssetImport(
    "model",
    (path, cr) => {
      set("model", modelName(path));
      setCredit(cr ?? undefined);
      setQ("");
    },
    rescan,
  );
  const players = useMemo(() => {
    // (a model in two game folders is one choice)
    const seen = new Set<string>();
    const out: { name: string; custom: boolean }[] = [];
    for (const m of models.data ?? []) {
      const n = modelName(m.path);
      if (n.includes("/") || seen.has(n.toLowerCase())) continue;
      seen.add(n.toLowerCase());
      out.push({ name: n, custom: m.kind === "custom" });
    }
    return out.sort((a, b) => Number(!(a.name in KNOWN)) - Number(!(b.name in KNOWN)) || a.name.localeCompare(b.name));
  }, [models.data]);
  const words = searchWords(q);
  const found = players.filter((m) => matches(words, m.name, KNOWN[m.name] ?? ""));
  // (the one it has is always among the first)
  const mine = players.find((m) => m.name.toLowerCase() === c.model.toLowerCase());
  const first = found.slice(0, FIRST);
  const shown = all || q ? found : mine && !first.includes(mine) ? [mine, ...first.slice(0, FIRST - 1)] : first;
  const tile = (value: string, label: string, pic: string, tag?: string) => (
    <button key={value || "_"} type="button" role="radio" aria-checked={c.model.toLowerCase() === value.toLowerCase()} className="cl-tile" data-model={value} onClick={() => set("model", value)}>
      <Portrait path={pic} />
      <span>{label}</span>
      {tag && <em>{tag}</em>}
    </button>
  );
  const teams = c.model_t || c.model_ct;
  return (
    <>
      <div className="cl-block">
        <label className="cl-field">
          <span>{tx("key.display")}</span>
          <input ref={name} className="search cl-name" value={c.display} maxLength={limits.maxDisplay} onChange={(e) => set("display", e.target.value)} />
        </label>
        <Problems list={p("display")} />
        <label className="cl-field">
          <span>{tx("key.desc")}</span>
          <input className="search" value={c.desc} maxLength={limits.maxDesc} placeholder={tx("descPh")} onChange={(e) => set("desc", e.target.value)} />
        </label>
        <Problems list={p("desc")} />
      </div>
      <Block title={tx("key.model")} note={tx("note.model")} problems={p("model")}>
        {!readOnly && (players.length > FIRST || q) && <input className="search cl-find" type="search" placeholder={tx("findLook")} aria-label={tx("findLook")} value={q} onChange={(e) => setQ(e.target.value)} />}
        <div className={`cl-tiles${imp.hot ? " hot" : ""}`} role="radiogroup" aria-label={tx("key.model")} {...imp.dropProps}>
            {!q && tile("", tx("model.teamOwn"), modelPath(c.team === "ct" ? STOCK_CT : STOCK_T))}
            {c.model && !mine && !q && tile(c.model, c.model, modelPath(c.model))}
            {shown.map((m) => tile(m.name, KNOWN[m.name] ?? m.name, modelPath(m.name), m.custom ? tr("weapons:file.custom") : undefined))}
          </div>
        {models.isPending && (
          <p className="muted">
            <span className="spinner" aria-hidden="true" /> {tx("findingLooks")}
          </p>
        )}
        {q && !found.length && <p className="muted">{tx("noLook")}</p>}
        {q && <ProjectFilesGroup kind="model" q={q} imp={imp} />}
        {!readOnly && (
          <div className="cl-under">
            {!q && found.length > shown.length && (
              <button type="button" className="btn small" onClick={() => setAll(true)}>
                {tx("allLooks", { count: found.length })}
              </button>
            )}
            <ImportBar kind="model" imp={imp} onRefresh={rescan} refreshing={models.isFetching} />
          </div>
        )}
        <CreditLine credit={credit} />
      </Block>
      <More open={p("model_t", "model_ct", "snd_pick").length > 0} hint={[teams ? tx("moreHints.teamLook") : "", c.snd_pick ? tx("moreHints.sound") : ""].filter(Boolean).join(", ") || tx("moreHints.look")}>
        <Block title={tx("key.model_t")} note={tx("note.model_team")} problems={p("model_t")}>
          <PlayerModel value={c.model_t} label={tx("key.model_t")} onChange={(v) => set("model_t", v)} />
        </Block>
        <Block title={tx("key.model_ct")} problems={p("model_ct")}>
          <PlayerModel value={c.model_ct} label={tx("key.model_ct")} onChange={(v) => set("model_ct", v)} />
        </Block>
        <Block title={tx("key.snd_pick")} problems={p("snd_pick")}>
          <SoundField value={c.snd_pick} max={1} label={tx("key.snd_pick")} onChange={(v) => set("snd_pick", v)} />
        </Block>
      </More>
    </>
  );
}
