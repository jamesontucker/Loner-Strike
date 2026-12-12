// The map picker's badges in the map simulator and Mode balance: both need a bot nav (without
// one the run is refused: "Bots don't know … yet"), so the list says so before the map is picked.

import type { MapInfo } from "../../../types";
import type { MapBadge, MapFacts } from "../common/MapBrowser";
import { tr } from "../../../i18n";

/** (what /api/tools/maps knows first, as MapBrowser's filters do; the map list's flag without it) */
export const navBadges = (m: MapInfo, f: MapFacts | undefined): MapBadge[] =>
  (f ? !!f.nav : m.nav) ? [{ text: tr("toolsCommon:botNav"), tone: "ok" }] : [{ text: tr("health:noNavBadge"), tone: "bad" }];
