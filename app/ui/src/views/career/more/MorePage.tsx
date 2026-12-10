// The Career additions' pages (mockups v6), opened inside the career's tabs (pages.ts).
import type { TabProps } from "../tabProps";
import type { MoreTab } from "./pages";
import ClanSite from "./ClanSite";
import SiteCustomizer from "./SiteCustomizer";
import RivalSite from "./RivalSite";
import Forum from "./Forum";
import Thread from "./Thread";
import Rivals from "./Rivals";
import Claim from "./Claim";
import Cup from "./Cup";
import Hltv from "./Hltv";
import Gear from "./Gear";
import Cabinet from "./Cabinet";
import Life from "./Life";
import Transfers from "./Transfers";
import MakePage from "./MakePage";
import Pickup from "./Pickup";
import World from "./World";
import Scrapbook from "../feel/Scrapbook";
import "./more.css";

export default function MorePage({ page, ...p }: TabProps & { page: MoreTab }) {
  switch (page) {
    case "m-site":
      return <ClanSite {...p} />;
    case "m-custom":
      return <SiteCustomizer {...p} />;
    case "m-rivalsite":
      return <RivalSite {...p} />;
    case "m-forum":
      return <Forum {...p} />;
    case "m-thread":
      return <Thread {...p} />;
    case "m-rivals":
      return <Rivals {...p} />;
    case "m-claim":
      return <Claim {...p} />;
    case "m-cup":
      return <Cup {...p} />;
    case "m-hltv":
      return <Hltv {...p} />;
    case "m-gear":
      return <Gear {...p} />;
    case "m-cabinet":
      return <Cabinet {...p} />;
    case "m-life":
      return <Life {...p} />;
    case "m-transfers":
      return <Transfers {...p} />;
    case "m-make":
      return <MakePage {...p} />;
    case "m-pickup":
      return <Pickup {...p} />;
    case "m-world":
      return <World {...p} />;
    case "m-scrapbook":
      return <Scrapbook {...p} />;
  }
}
