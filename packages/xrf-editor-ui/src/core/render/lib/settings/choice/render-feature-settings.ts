import {
  RenderAmbientOcclusionGtaoSettings,
  RenderAmbientOcclusionRtaoSettings,
  RenderAmbientOcclusionSettings,
  RenderAmbientOcclusionVbaoSettings,
  RenderCameraSettings,
  RenderContactShadowSettings,
  RenderDebandingSettings,
  RenderExposureSettings,
  RenderFogSettings,
  RenderFoliageSettings,
  RenderGlassSettings,
  RenderGradingSettings,
  RenderGrassSettings,
  RenderIndirectLightSettings,
  RenderLightsSettings,
  RenderLodSettings,
  RenderMipChainBloomSettings,
  RenderParallaxSettings,
  RenderRainSettings,
  RenderReflectionSettings,
  RenderRefractiveWaterSettings,
  RenderSettings,
  RenderShadowSettings,
  RenderTerrainSettings,
  RenderUpscalingSettings,
  RenderViewFeatures,
  RenderViewOutput,
  RenderVolumetricSettings,
  RenderWaterSettings,
} from "@xrf/ipc/types/xrf-renderer-contract";

import { TSettled } from "@/core/render/lib/settings/schema/render-settled";

/**
 * Features a viewport takes from the tool's settings, some of which a view overrides.
 */
export type TRenderViewFeatureKey =
  | "ambientOcclusion"
  | "antialiasing"
  | "camera"
  | "colorSpace"
  | "debanding"
  | "displayTransform"
  | "mipChainBloom"
  | "exposure"
  | "fog"
  | "glass"
  | "grading"
  | "grass"
  | "indirectLight"
  | "isDepthPrepassed"
  | "isOcclusionCulled"
  | "lightLevel"
  | "lights"
  | "lod"
  | "parallax"
  | "rain"
  | "reflections"
  | "shadows"
  | "sunTint"
  | "terrain"
  | "tonemap"
  | "volumetric"
  | "water";

/**
 * Renderer features of every viewport, set by a preset and the changes on top of it.
 *
 * A feature that is off costs nothing: its passes leave the frame and its targets are freed.
 */
export interface IRenderFeatureSettings extends TSettled<
  Pick<RenderViewFeatures, TRenderViewFeatureKey> &
    Pick<RenderViewOutput, "upscaling"> &
    Pick<RenderSettings, "textureFiltering" | "textureQuality">
> {}

export type TRenderAmbientOcclusionVbaoSettings = TSettled<RenderAmbientOcclusionVbaoSettings>;

export type TRenderAmbientOcclusionGtaoSettings = TSettled<RenderAmbientOcclusionGtaoSettings>;

export type TRenderAmbientOcclusionRtaoSettings = TSettled<RenderAmbientOcclusionRtaoSettings>;

export type TRenderAmbientOcclusionSettings = TSettled<RenderAmbientOcclusionSettings>;

export type TRenderCameraSettings = TSettled<RenderCameraSettings>;

export type TRenderContactShadowSettings = TSettled<RenderContactShadowSettings>;

export type TRenderDebandingSettings = TSettled<RenderDebandingSettings>;

export type TRenderMipChainBloomSettings = TSettled<RenderMipChainBloomSettings>;

export type TRenderGradingSettings = TSettled<RenderGradingSettings>;

export type TRenderRefractiveWaterSettings = TSettled<RenderRefractiveWaterSettings>;

export type TRenderExposureSettings = TSettled<RenderExposureSettings>;

export type TRenderFogSettings = TSettled<RenderFogSettings>;

export type TRenderFoliageSettings = TSettled<RenderFoliageSettings>;

export type TRenderGlassSettings = TSettled<RenderGlassSettings>;

export type TRenderGrassSettings = TSettled<RenderGrassSettings>;

export type TRenderIndirectLightSettings = TSettled<RenderIndirectLightSettings>;

export type TRenderLightsSettings = TSettled<RenderLightsSettings>;

export type TRenderLodSettings = TSettled<RenderLodSettings>;

export type TRenderParallaxSettings = TSettled<RenderParallaxSettings>;

export type TRenderRainSettings = TSettled<RenderRainSettings>;

export type TRenderReflectionSettings = TSettled<RenderReflectionSettings>;

export type TRenderShadowSettings = TSettled<RenderShadowSettings>;

export type TRenderTerrainSettings = TSettled<RenderTerrainSettings>;

export type TRenderUpscalingSettings = TSettled<RenderUpscalingSettings>;

export type TRenderVolumetricSettings = TSettled<RenderVolumetricSettings>;

export type TRenderWaterSettings = TSettled<RenderWaterSettings>;

/**
 * Light and display settings: the colour space, light level, sun tint, display transform and tonemap.
 */
export type TRenderLightSettings = Pick<
  IRenderFeatureSettings,
  "colorSpace" | "displayTransform" | "lightLevel" | "sunTint" | "tonemap"
>;

/**
 * Edge smoothing and texture filtering settings.
 */
export type TRenderAntialiasingSettings = Pick<IRenderFeatureSettings, "antialiasing" | "textureFiltering">;

/**
 * Settings that skip geometry which would not show in the frame.
 */
export type TRenderCullingSettings = Pick<IRenderFeatureSettings, "isDepthPrepassed" | "isOcclusionCulled">;
