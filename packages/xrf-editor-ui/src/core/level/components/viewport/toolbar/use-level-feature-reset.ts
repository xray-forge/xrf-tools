import { useInjection } from "@wirestate/react";
import { Optional } from "@xrf/types";
import { useCallback } from "react";

import {
  TLevelFeatureGroupKey,
  useLevelFeatureOverride,
} from "@/core/level/components/viewport/toolbar/use-level-feature-override";
import { useLevelRenderFeatures } from "@/core/level/components/viewport/toolbar/use-level-render-features";
import { ILevelFeatureOptions, isLevelFeatureSet } from "@/core/level/lib/features/level-feature-options";
import { LevelViewService } from "@/core/level/services/level-view";
import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";

/**
 * Label of a reset to the values of Settings › Rendering.
 */
export const LEVEL_SETTINGS_RESET_LABEL: string = "Back to the settings";

/**
 * Label of a reset to the game's own value.
 */
export const LEVEL_GAME_RESET_LABEL: string = "Reset to the game's";

/**
 * Returns the reset of a popover section that overrides a feature group.
 *
 * @param key - Feature group to reset.
 * @param unset - Values the view keeps after the reset, when the popover owns only part of the group; by default none.
 * @returns The reset, or `undefined` while the view draws the group as the settings do.
 */
export function useLevelFeatureReset<K extends TLevelFeatureGroupKey & keyof IRenderFeatureSettings>(
  key: K,
  unset?: ILevelFeatureOptions[K]
): Optional<() => void> {
  const viewService: LevelViewService = useInjection(LevelViewService);
  const { settings, features } = useLevelRenderFeatures();
  const { reset } = useLevelFeatureOverride(key);

  const resetPart = useCallback(
    () => viewService.setFeatures({ ...viewService.features, [key]: unset }),
    [viewService, key, unset]
  );

  if (!isLevelFeatureSet(key, settings, features, unset)) {
    return undefined;
  }

  return unset === undefined ? reset : resetPart;
}
