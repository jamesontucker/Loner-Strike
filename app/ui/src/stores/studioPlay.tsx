import { useEffect } from "react";
import { create } from "zustand";

// "Test in Play" (crossLinks.tsx): each studio's one way to play what's open in it. The studio
// page registers its action here while it's open (it closes over the page's own state), and the
// header's button (and the focus bar's, where the header is hidden) runs it.
//   run:    starts a game with the open item (the studio's own play: Playtest, Play it, Try it…)
//   reason: why it can't run now (nothing open, problems to fix): the button is off and says so
//   busy:   the action is running (the button shows a spinner and `busyLabel`)
//   info:   what the button does in this studio (its tooltip)
//   inPage: the studio's own bar has the button (the map editor's, beside Save): the header doesn't
export type StudioPlay = { run: () => void; reason?: string; busy?: boolean; busyLabel?: string; info?: string; inPage?: boolean };

export const useStudioPlay = create<{ tool: string; play: StudioPlay | null }>(() => ({ tool: "", play: null }));

/** Registers the open studio's play action (`tool` is its id in views/tools/registry.tsx); it's
 *  taken away when the page closes. Pass `null` when the page has nothing open. */
export function useRegisterStudioPlay(tool: string, play: StudioPlay | null) {
  useEffect(() => {
    useStudioPlay.setState({ tool, play });
  });
  useEffect(
    () => () => {
      if (useStudioPlay.getState().tool === tool) useStudioPlay.setState({ tool: "", play: null });
    },
    [tool],
  );
}

/** The same as a component, for a page that returns early while it loads (hooks can't follow an
 *  early return): rendered in the page's JSX. */
export function StudioPlayAction({ tool, play }: { tool: string; play: StudioPlay | null }) {
  useRegisterStudioPlay(tool, play);
  return null;
}
