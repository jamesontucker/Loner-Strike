// A saved skin in 3D (Community's Publish takes its picture from here): the skin's first model
// with its textures over the game's own.
import { useQuery } from "@tanstack/react-query";
import { useMemo } from "react";
import { ModelView } from "../assets/ModelView";
import { getSkin, modelTextures, skinBundle } from "./skinsApi";
import { tr } from "../../../i18n";

const NO_BODY: number[] = [];

export default function SkinPreview({ id }: { id: string }) {
  const skin = useQuery({ queryKey: ["skins", "file", id], queryFn: () => getSkin(id) });
  // (a skin file without models - old or hand-edited - says so instead of taking the page down)
  const models = skin.data?.models ?? [];
  const m = models.find((x) => x.slot === "v") ?? models[0];
  const base = useQuery({ queryKey: ["skins", "model", m?.path, false], queryFn: () => modelTextures(m!.path, false), enabled: !!m, staleTime: Infinity, refetchOnWindowFocus: false });
  const bundle = useQuery({ queryKey: ["skins", "bundle", m?.path, false], queryFn: ({ signal }) => skinBundle(m!.path, false, signal), enabled: !!m, staleTime: Infinity, refetchOnWindowFocus: false });
  const item = useMemo(() => (m ? { folder: "", path: m.path } : null), [m?.path]); // eslint-disable-line react-hooks/exhaustive-deps
  const urls = useMemo(() => base.data?.textures.map((t) => (m?.textures ?? []).find((x) => x.index === t.index && x.width === t.width && x.height === t.height)?.png ?? t.png), [base.data, m]);
  const err = skin.error || base.error || bundle.error;
  if (err) return <p className="muted">{String((err as Error).message || err)}</p>;
  if (skin.data && !m) return <p className="muted">{tr("skins:couldntOpenModel")}</p>;
  if (!m || !item || !bundle.data || !urls) return <p className="muted"><span className="spinner" aria-hidden="true" /> {tr("skins:loading3d")}</p>;
  return <ModelView item={item} bundle={bundle.data} skin={0} body={NO_BODY} anim={null} playing={false} wire={false} camera="skin-publish" textureUrls={urls} />;
}
