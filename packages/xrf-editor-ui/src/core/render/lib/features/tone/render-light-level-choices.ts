import { formatNumber } from "@xrf/format";
import { ERenderColorSpace, ERenderLightLevel, RenderLightLevel } from "@xrf/ipc/types/xrf-renderer-contract";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";

/**
 * Options of the light level.
 */
export const RENDER_LIGHT_LEVEL_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderLightLevel>> = [
  { label: "Authored", value: ERenderLightLevel.AUTHORED },
  { label: "Anchored", value: ERenderLightLevel.ANCHORED },
  { label: "Physical", value: ERenderLightLevel.PHYSICAL },
];

/**
 * Returns whether lights shine at the anchored level, which linear lighting alone has.
 */
export function isAnchoredLight(features: IRenderFeatureSettings): boolean {
  return features.colorSpace === ERenderColorSpace.LINEAR && features.lightLevel === ERenderLightLevel.ANCHORED;
}

/**
 * Formats a sun tint to two decimals.
 */
export function formatSunTint(value: number): string {
  return formatNumber(value, 2);
}
