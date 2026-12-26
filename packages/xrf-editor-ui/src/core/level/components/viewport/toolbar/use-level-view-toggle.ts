import { useInjection } from "@wirestate/react";
import { useCallback, useMemo } from "react";

import { ILevelViewOptions } from "@/core/level/lib/view/level-view-options";
import { LevelViewService } from "@/core/level/services/level-view";

/**
 * State of a toolbar switch and its toggle.
 */
export interface ILevelViewToggle {
  isOn: boolean;
  toggle: () => void;
}

/**
 * Returns the state and toggle of one view option.
 */
export function useLevelViewToggle(option: keyof ILevelViewOptions): ILevelViewToggle {
  const viewService: LevelViewService = useInjection(LevelViewService);
  const isOn: boolean = viewService.options[option];

  const toggle = useCallback(() => viewService.toggleOption(option), [viewService, option]);

  return useMemo(() => ({ isOn, toggle }), [isOn, toggle]);
}
