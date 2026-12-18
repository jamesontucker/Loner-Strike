// The Tools section: an overview of cards, or one tool (views/tools/registry.tsx), each
// loaded the first time it's opened. The sidebar lists the tools under Tools; every tool has
// an address: go("tools", "<id>") or go("tools", "<id>:<arg>"), go("tools", "overview") for
// the cards. The page itself loads lazily too, with three.js in its own chunk.

import { DocsLink, ReferenceLink, TOOL_DOCS, TOOL_REFERENCE } from "../DocsLink"; // P5
import { Suspense, useEffect } from "react";
import { ON_THIS_COMPUTER } from "../../api";
import { useNav } from "../../store";
import { useToolPage } from "../../stores/toolPage";
import { useTools } from "../../stores/tools";
import type { MapInfo } from "../../types";
import { Icon } from "../../icons";
import { lazyPage, SectionHead, Skeleton } from "../../ui";
import { CREATE_GROUPS, TOOL_GROUP_BLURBS, toolGroupLabel, TOOLS } from "./registry";
import { SeeAlso, TestInPlay } from "../../crossLinks";
import { lastTool, rememberWhereYouAre, useReportedAddress } from "./common/address";
import { Breadcrumbs, FocusButton, FocusPill, openAddress, useShell, useToolsShell } from "./common/shell";
import { ToolKeys } from "./common/Shortcuts";
import { ToolHistory } from "./common/History";
import "./tools.css";
import "./common/common.css";
import { tr, useLang, type Vars } from "../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "tools");

const PAGES = new Map(TOOLS.map((t) => [t.id, lazyPage(t.load)]));

export default function Tools({ maps }: { maps: MapInfo[] }) {
  // a language picked while a tool is open: the whole page re-renders in it
  useLang((s) => s.lang);
  const focus = useNav((s) => s.focus);
  const tool = useToolPage((s) => s.tool);
  const entry = TOOLS.find((t) => t.id === tool);
  const Page = entry && PAGES.get(entry.id);
  // (a recording opened from Career says what it is: weekKit useReplay)
  const careerReplay = useTools((s) => s.careerReplay);
  const openRecording = useTools((s) => s.replay);
  // bumped to start the page over (a crumb, Back)
  const n = useShell((s) => s.n);
  // the docs section for the header's Docs button (Community's Publish has its own)
  const where = useReportedAddress(entry?.id ?? "");
  const docs = entry && (entry.id === "community" && where?.startsWith("community:publish") ? "publishing" : TOOL_DOCS[entry.id]);

  // Back landing in Tools opens where it was; with nothing asked for, where you were last time
  useToolsShell(() => {
    if (!useNav.getState().focus && !useToolPage.getState().tool && lastTool()) openAddress(lastTool());
  });
  useEffect(() => rememberWhereYouAre(), []);

  // opened on a tool from the sidebar or elsewhere in the app
  useEffect(() => {
    if (!focus) return;
    openAddress(focus);
    useNav.getState().clearFocus();
  }, [focus]);

  if (!ON_THIS_COMPUTER)
    return (
      <>
        <SectionHead title={tr("nav:hub.create")} />
        <div className="panel">
          <h3>{tx("computer")}</h3>
          <p className="muted measure">{tx("toolsWorkComputerRunning")}</p>
        </div>
      </>
    );
  if (!entry || !Page)
    return (
      <>
        <Overview />
        <ToolKeys />
      </>
    );
  return (
    <>
      {/* (focus mode hides what the app shows above this) */}
      <span className="tools-start" hidden />
      <div className="section-head tools-head">
        <Breadcrumbs />
        <div className="section-title">
          <h2>{entry.label}</h2>
          <div className="section-actions">
            {/* (2.0: every studio, the same button in the same place) */}
            {entry.group === "Studios" && <TestInPlay tool={entry.id} />}
            <ToolHistory tool={entry.id} />
            {docs && <DocsLink to={docs} what={docs === "publishing" ? "publishing" : entry.label} />}
            {TOOL_REFERENCE()[entry.id] && <ReferenceLink page={TOOL_REFERENCE()[entry.id].page} what={TOOL_REFERENCE()[entry.id].what} />}
            <FocusButton />
          </div>
        </div>
        <p>
          {entry.id === "replay" && careerReplay && careerReplay.id === openRecording ? careerReplay.title : entry.blurb} <SeeAlso from={`tools:${entry.id}`} />
        </p>
      </div>
      <FocusPill label={entry.label} actions={entry.group === "Studios" ? <TestInPlay tool={entry.id} /> : undefined} />
      <Suspense fallback={<Skeleton rows={4} />}>
        <Page key={`${entry.id}:${n}`} maps={maps} />
      </Suspense>
      <ToolKeys />
    </>
  );
}

/** Create's tools as cards, grouped like the sidebar (the Library's and Community's are in their hubs). */
function Overview() {
  const go = useNav((s) => s.go);
  return (
    <>
      <SectionHead
        title={tr("nav:hub.create")}
        note={
          <>
            {tx("makeOwnMapsModes")}
          </>
        }
      />
      {CREATE_GROUPS.map((g) => (
        <section key={g} className="tools-cards-group">
          <h3 className="tools-cards-head">{toolGroupLabel(g)}</h3>
          <p className="tools-cards-blurb">{TOOL_GROUP_BLURBS[g]}</p>
          <div className="tools-cards">
            {TOOLS.filter((t) => t.group === g).map((t) => (
              <button key={t.id} className="tools-card" title={t.blurb} onClick={() => go("tools", t.id)}>
                <span className="tools-card-icon">
                  <Icon name={t.icon ?? "tools"} size={22} />
                </span>
                <span className="tools-card-title">
                  {t.label}
                </span>
                <span className="tools-card-blurb">{t.blurb}</span>
              </button>
            ))}
          </div>
        </section>
      ))}
    </>
  );
}
