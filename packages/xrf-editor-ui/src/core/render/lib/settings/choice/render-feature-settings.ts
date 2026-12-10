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

/** The features a viewport resolves from the tool's settings, a view overriding some of them. */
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
 * What the renderer's features are set to: the same for every viewport, chosen as a preset and whatever was changed
 * on top of it. A feature that is off costs nothing: its passes leave the frame and its targets are freed.
 */
export interface IRenderFeatureSettings extends TSettled<
  Pick<RenderViewFeatures, TRenderViewFeatureKey> &
    Pick<RenderViewOutput, "upscaling"> &
    Pick<RenderSettings, "textureFiltering" | "textureLod">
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

/** What the frame is lit in and how it is shown: the colour space, its levels and sun tint, its display and tonemap. */
export type TRenderLightSettings = Pick<
  IRenderFeatureSettings,
  "colorSpace" | "displayTransform" | "lightLevel" | "sunTint" | "tonemap"
>;

/** What the renderer leaves out of a frame because none of it would show. */
export type TRenderCullingSettings = Pick<IRenderFeatureSettings, "isDepthPrepassed" | "isOcclusionCulled">;
