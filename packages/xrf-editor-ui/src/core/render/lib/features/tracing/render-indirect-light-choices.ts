import { formatCount, formatPercent } from "@xrf/format";
import { ERenderIndirectLightMode } from "@xrf/ipc/types/xrf-renderer-contract";

import { toRenderLimits } from "@/core/render/lib/features/render-limits";
import { ERenderSettingControl, toRenderSettings, TRenderSettings } from "@/core/render/lib/features/render-setting";
import { formatOcclusionRadius } from "@/core/render/lib/features/tracing/render-ambient-occlusion-choices";
import { TRenderIndirectLightSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

/**
 * Formats the intensity of the bounced light as a percentage.
 */
export function formatIndirectLightIntensity(intensity: number): string {
  return formatPercent(intensity);
}

/**
 * Returns whether the game's hemisphere and ambient light are used, so the gathering values change nothing.
 */
function isEngineIndirectLight(indirectLight: TRenderIndirectLightSettings): boolean {
  return indirectLight.mode === ERenderIndirectLightMode.AMBIENT;
}

/**
 * Control declarations of the indirect light settings.
 */
export const RENDER_INDIRECT_LIGHT_SETTINGS: TRenderSettings<TRenderIndirectLightSettings> = toRenderSettings(
  RENDER_FEATURE_SCHEMA.indirectLight,
  {
    intensity: {
      control: ERenderSettingControl.SLIDER,
      format: formatIndirectLightIntensity,
      isInert: isEngineIndirectLight,
      label: "Intensity",
      limits: toRenderLimits(RENDER_FEATURE_SCHEMA.indirectLight.intensity, 0.05),
    },
    // Drawn by its own toggle, which turns on the screen-space mode and describes the mode in use.
    mode: {
      control: ERenderSettingControl.CUSTOM,
      label: "Indirect light",
    },
    radius: {
      control: ERenderSettingControl.SLIDER,
      format: formatOcclusionRadius,
      isInert: isEngineIndirectLight,
      label: "Bounce radius",
      limits: toRenderLimits(RENDER_FEATURE_SCHEMA.indirectLight.radius, 0.25),
    },
    steps: {
      control: ERenderSettingControl.SLIDER,
      format: formatCount,
      isInert: isEngineIndirectLight,
      label: "Bounce steps",
      limits: toRenderLimits(RENDER_FEATURE_SCHEMA.indirectLight.steps, 1),
    },
  }
);
