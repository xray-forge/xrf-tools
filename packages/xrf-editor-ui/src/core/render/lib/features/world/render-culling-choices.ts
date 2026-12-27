import { formatNumber } from "@xrf/format";

import { IRenderLimits, toRenderLimits } from "@/core/render/lib/features/render-limits";
import {
  ERenderSettingControl,
  IRenderSliderSetting,
  toRenderSettings,
  TRenderSettings,
} from "@/core/render/lib/features/render-setting";
import { TRenderCullingSettings, TRenderLodSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

/**
 * Control declarations of the culling settings.
 */
export const RENDER_CULLING_SETTINGS: TRenderSettings<TRenderCullingSettings> = toRenderSettings(
  RENDER_FEATURE_SCHEMA,
  {
    isDepthPrepassed: {
      control: ERenderSettingControl.CHECKBOX,
      label: "Opaque depth pass",
    },
    isOcclusionCulled: {
      control: ERenderSettingControl.CHECKBOX,
      label: "Occlusion culling",
    },
  }
);

/**
 * Formats the scale of every threshold to two decimals.
 */
export function formatLodScale(scale: number): string {
  return formatNumber(scale, 2);
}

/**
 * Formats a screen area threshold as a whole number.
 */
export function formatLodArea(area: number): string {
  return formatNumber(area, 0);
}

/**
 * Formats the screen area below which an instance is discarded, to one decimal.
 */
export function formatLodDiscard(area: number): string {
  return formatNumber(area, 1);
}

/**
 * Creates the slider of an engine threshold by screen coverage.
 *
 * @param label - Name of the threshold.
 * @param limits - Bounds the renderer's schema gives it.
 * @param format - Formats the threshold.
 */
function toLodSlider(
  label: string,
  limits: IRenderLimits,
  format: (value: number) => string
): IRenderSliderSetting<TRenderLodSettings> {
  return { control: ERenderSettingControl.SLIDER, format, label, limits };
}

/**
 * Control declarations of the level of detail settings, in the order of the engine's console (`xrRender_console.cpp`).
 */
export const RENDER_LOD_SETTINGS: TRenderSettings<TRenderLodSettings> = toRenderSettings(RENDER_FEATURE_SCHEMA.lod, {
  geometryLod: toLodSlider("Detail scale", toRenderLimits(RENDER_FEATURE_SCHEMA.lod.geometryLod, 0.05), formatLodScale),
  isImpostors: {
    control: ERenderSettingControl.CHECKBOX,
    label: "Impostors",
  },
  ssaA: toLodSlider("Impostor below", toRenderLimits(RENDER_FEATURE_SCHEMA.lod.ssaA, 1), formatLodArea),
  ssaB: toLodSlider("Trees above", toRenderLimits(RENDER_FEATURE_SCHEMA.lod.ssaB, 1), formatLodArea),
  ssaDiscard: toLodSlider("Cull below", toRenderLimits(RENDER_FEATURE_SCHEMA.lod.ssaDiscard, 0.5), formatLodDiscard),
  ssaGlodEnd: toLodSlider(
    "Lowest detail below",
    toRenderLimits(RENDER_FEATURE_SCHEMA.lod.ssaGlodEnd, 1),
    formatLodArea
  ),
  ssaGlodStart: toLodSlider(
    "Full detail above",
    toRenderLimits(RENDER_FEATURE_SCHEMA.lod.ssaGlodStart, 8),
    formatLodArea
  ),
});
