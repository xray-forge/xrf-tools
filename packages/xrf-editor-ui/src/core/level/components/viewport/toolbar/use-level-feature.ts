import {
  ILevelFeatureOverride,
  useLevelFeatureOverride,
} from "@/core/level/components/viewport/toolbar/use-level-feature-override";
import { useLevelRenderFeatures } from "@/core/level/components/viewport/toolbar/use-level-render-features";
import {
  ILevelFeatureState,
  TLevelFeatureKey,
  toLevelFeatureState,
} from "@/core/level/lib/features/level-feature-options";
import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";

/**
 * State and setters of a feature group with a toolbar toggle.
 */
export interface ILevelFeature<K extends TLevelFeatureKey> extends ILevelFeatureOverride<K> {
  state: ILevelFeatureState<IRenderFeatureSettings[K]>;
}

/**
 * Returns the state and setters of a feature group with a toolbar toggle.
 */
export function useLevelFeature<K extends TLevelFeatureKey>(key: K): ILevelFeature<K> {
  const { settings, features } = useLevelRenderFeatures();
  const override: ILevelFeatureOverride<K> = useLevelFeatureOverride(key);

  return { ...override, state: toLevelFeatureState(key, settings, features) };
}
