import { useInjection } from "@wirestate/react";
import { useCallback, useMemo } from "react";

import { ILevelFeatureOptions } from "@/core/level/lib/features/level-feature-options";
import { LevelViewService } from "@/core/level/services/level-view";

/**
 * Key of a view feature that is a group of settings rather than one value.
 */
export type TLevelFeatureGroupKey = {
  [K in keyof ILevelFeatureOptions]: ILevelFeatureOptions[K] extends object ? K : never;
}[keyof ILevelFeatureOptions];

/**
 * Setters for a view's override of one feature group.
 */
export interface ILevelFeatureOverride<K extends TLevelFeatureGroupKey> {
  /** Sets some values of the group and keeps the rest. */
  set: (part: ILevelFeatureOptions[K]) => void;
  /**
   * Sets some values of a nested group.
   *
   * Only values the view has set are stored, so the others keep following the settings.
   */
  setNested: <G extends keyof Required<ILevelFeatureOptions[K]>>(
    group: G,
    part: Partial<NonNullable<Required<ILevelFeatureOptions[K]>[G]>>
  ) => void;
  /** Clears the view's override of the whole group. */
  reset: () => void;
}

/**
 * Returns the setters for the view's override of a feature group.
 */
export function useLevelFeatureOverride<K extends TLevelFeatureGroupKey>(key: K): ILevelFeatureOverride<K> {
  const viewService: LevelViewService = useInjection(LevelViewService);

  const set = useCallback(
    (part: ILevelFeatureOptions[K]) =>
      viewService.setFeatures({ ...viewService.features, [key]: { ...viewService.features[key], ...part } }),
    [viewService, key]
  );

  const setNested = useCallback(
    <G extends keyof Required<ILevelFeatureOptions[K]>>(
      group: G,
      part: Partial<NonNullable<Required<ILevelFeatureOptions[K]>[G]>>
    ) => {
      const own: Required<ILevelFeatureOptions[K]> = viewService.features[key] as Required<ILevelFeatureOptions[K]>;

      viewService.setFeatures({
        ...viewService.features,
        [key]: { ...own, [group]: { ...(own[group] ?? {}), ...part } },
      });
    },
    [viewService, key]
  );

  const reset = useCallback(() => viewService.resetFeatures([key]), [viewService, key]);

  return useMemo(() => ({ reset, set, setNested }), [reset, set, setNested]);
}
