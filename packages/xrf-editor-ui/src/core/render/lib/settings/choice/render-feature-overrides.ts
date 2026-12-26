import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";

/**
 * Override of a feature: any part of a group and its nested groups, or a whole value.
 */
type TRenderFeatureOverride<T> =
  T extends ReadonlyArray<unknown> ? T : T extends object ? { [K in keyof T]?: TRenderFeatureOverride<T[K]> } : T;

/**
 * Override of every feature, derived from the settings' type.
 */
type TRenderFeatureOverrideGroups = {
  [K in keyof IRenderFeatureSettings]?: TRenderFeatureOverride<IRenderFeatureSettings[K]>;
};

/**
 * Changes on top of a preset, by feature.
 */
export interface IRenderFeatureOverrides extends TRenderFeatureOverrideGroups {}
