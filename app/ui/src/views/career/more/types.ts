// view.more (career/more.rs view): the Career additions' data. Each page group keeps its own part.
import type { SiteView } from "./types-site";
import type { AccuseView, CupsView, RepView, RestView, RivalryView } from "./types-league";
import type { BudgetView, EventsView, GearView, LifeView, LooksView, PickupView, TransfersView, WorldView } from "./types-people";

/** a "when" stamp on posts, news, memories */
export type When = { season: string; week: number; year: number };
/** one of our questions still open in the Locker room (it takes its default when the next night starts) */
export type OpenQuestion = { id: string; who: string; default: number; choices: number };

export type MoreView = {
  events: EventsView;
  world: WorldView;
  open: OpenQuestion[];
  rest: RestView;
  gear: GearView;
  life: LifeView;
  rivalry: RivalryView;
  rep: RepView;
  looks: LooksView;
  site: SiteView;
  accuse: AccuseView;
  cups: CupsView;
  transfers: TransfersView;
  pickup: PickupView;
  budget: BudgetView;
};
