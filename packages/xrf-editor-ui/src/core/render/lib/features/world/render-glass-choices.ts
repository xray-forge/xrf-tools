import { formatNumber } from "@xrf/format";
import { ERenderGlassMode, RenderGlassMode } from "@xrf/ipc/types/xrf-renderer-contract";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import { toRenderLimits } from "@/core/render/lib/features/render-limits";
import { ERenderSettingControl, toRenderSettings, TRenderSettings } from "@/core/render/lib/features/render-setting";
import { TRenderGlassSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

/**
 * Options of the glass mode.
 */
export const RENDER_GLASS_MODE_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderGlassMode>> = [
  { label: "Blended", value: ERenderGlassMode.BLENDED },
  { label: "Refractive", value: ERenderGlassMode.REFRACTIVE },
];

/**
 * Formats a strength of the refractive glass.
 */
export function formatGlassStrength(strength: number): string {
  return formatNumber(strength, 2);
}

/**
 * Control declarations of the glass settings.
 */
export const RENDER_GLASS_SETTINGS: TRenderSettings<TRenderGlassSettings> = toRenderSettings(
  RENDER_FEATURE_SCHEMA.glass,
  {
    mode: {
      control: ERenderSettingControl.CHOICE,
      label: "Mode",
      options: RENDER_GLASS_MODE_OPTIONS,
    },
    refraction: {
      control: ERenderSettingControl.SLIDER,
      format: formatGlassStrength,
      isInert: (glass: TRenderGlassSettings) => glass.mode === ERenderGlassMode.BLENDED,
      label: "Refraction",
      limits: toRenderLimits(RENDER_FEATURE_SCHEMA.glass.refraction, 0.05),
    },
  }
);
