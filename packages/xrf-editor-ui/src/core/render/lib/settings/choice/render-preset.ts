import {
  ERenderAmbientOcclusionMethod,
  ERenderAntialiasing,
  ERenderBloomMode,
  ERenderColorSpace,
  ERenderContactShadowMode,
  ERenderDebandingMode,
  ERenderDisplayTransform,
  ERenderFogMode,
  ERenderFoliageMode,
  ERenderGlassMode,
  ERenderIndirectLightMode,
  ERenderLightLevel,
  ERenderLightShadowFilter,
  ERenderParallaxMode,
  ERenderRainDropsMode,
  ERenderRainMode,
  ERenderReflectionMode,
  ERenderReflectionProbeResolution,
  ERenderTerrainTiling,
  ERenderTextureFiltering,
  ERenderTonemapMode,
  ERenderTraceSize,
  ERenderVolumetricMode,
  ERenderWaterMode,
  RENDER_MAX_CONTACT_SHADOW_LIGHTS,
  RENDER_MAX_SHADOW_FILTER,
} from "@xrf/ipc/types/xrf-renderer-contract";

import {
  DEFAULT_RENDER_AMBIENT_OCCLUSION_SETTINGS,
  DEFAULT_RENDER_CAMERA_SETTINGS,
  DEFAULT_RENDER_CONTACT_SHADOW_SETTINGS,
  DEFAULT_RENDER_DEBANDING_SETTINGS,
  DEFAULT_RENDER_ENHANCED_BLOOM_SETTINGS,
  DEFAULT_RENDER_EXPOSURE_SETTINGS,
  DEFAULT_RENDER_FOG_SETTINGS,
  DEFAULT_RENDER_FOLIAGE_SETTINGS,
  DEFAULT_RENDER_GLASS_SETTINGS,
  DEFAULT_RENDER_GRADING_SETTINGS,
  DEFAULT_RENDER_GRASS_SETTINGS,
  DEFAULT_RENDER_INDIRECT_LIGHT_SETTINGS,
  DEFAULT_RENDER_LIGHTS_SETTINGS,
  DEFAULT_RENDER_LOD_SETTINGS,
  DEFAULT_RENDER_PARALLAX_SETTINGS,
  DEFAULT_RENDER_RAIN_SETTINGS,
  DEFAULT_RENDER_REFLECTION_SETTINGS,
  DEFAULT_RENDER_SHADOW_SETTINGS,
  DEFAULT_RENDER_TERRAIN_SETTINGS,
  DEFAULT_RENDER_UPSCALING_SETTINGS,
  DEFAULT_RENDER_VOLUMETRIC_SETTINGS,
  DEFAULT_RENDER_WATER_SETTINGS,
} from "@/core/render/lib/settings/choice/render-feature-defaults";
import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";

/**
 * Named set of features.
 *
 * `Editing` puts responsiveness before looks. `Base` is the tool's look with every Enhanced mode at a cheap quality.
 * `Enhanced` is the same look at its best, without ray reconstruction and traced occlusion.
 */
export enum ERenderPreset {
  EDITING = "editing",
  BASE = "base",
  ENHANCED = "enhanced",
}

/**
 * Tool's look: the Enhanced modes, each at a quality a modest GPU holds.
 */
const BASE_PRESET: IRenderFeatureSettings = {
  // Unlike XeGTAO, VBAO lets light through behind grass and fences.
  ambientOcclusion: {
    ...DEFAULT_RENDER_AMBIENT_OCCLUSION_SETTINGS,
    gtao: { slices: 2, steps: 2 },
    method: ERenderAmbientOcclusionMethod.VBAO,
    rtao: { rays: 2 },
    vbao: { ...DEFAULT_RENDER_AMBIENT_OCCLUSION_SETTINGS.vbao, steps: 5 },
  },
  // The hashed alpha of cut-outs and the jitter need a temporal resolve.
  antialiasing: ERenderAntialiasing.TAA,
  // No camera effects, which are a matter of taste.
  camera: DEFAULT_RENDER_CAMERA_SETTINGS,
  // Gamma until linear lighting is calibrated.
  colorSpace: ERenderColorSpace.GAMMA,
  // Smooths the sky's bands in its own textures and leaves the rest of the frame.
  debanding: { ...DEFAULT_RENDER_DEBANDING_SETTINGS, mode: ERenderDebandingMode.SMOOTHED },
  // Applies only where a view lights in linear light.
  displayTransform: ERenderDisplayTransform.ENGINE,
  mipChainBloom: { ...DEFAULT_RENDER_ENHANCED_BLOOM_SETTINGS, mode: ERenderBloomMode.MIP_CHAIN },
  exposure: DEFAULT_RENDER_EXPOSURE_SETTINGS,
  // Thickens the fog low down and scatters the frame's bright parts into it, in four small passes.
  fog: { ...DEFAULT_RENDER_FOG_SETTINGS, mode: ERenderFogMode.HEIGHT },
  glass: { ...DEFAULT_RENDER_GLASS_SETTINGS, mode: ERenderGlassMode.REFRACTIVE },
  grading: DEFAULT_RENDER_GRADING_SETTINGS,
  // Planted to 150 m, not the engine's 49, whose edge shows on the slopes ahead. Shadowed by contact shadows alone, to
  // 75 m: cards in the cascades cost more than they show.
  grass: {
    ...DEFAULT_RENDER_GRASS_SETTINGS,
    foliage: { ...DEFAULT_RENDER_FOLIAGE_SETTINGS, mode: ERenderFoliageMode.FLOW_FIELD },
    isAligned: true,
    isShadowed: true,
    radius: 150,
    shadowCascades: 0,
    shadowRadius: 75,
  },
  // Bounces light in the occlusion's own search.
  indirectLight: { ...DEFAULT_RENDER_INDIRECT_LIGHT_SETTINGS, mode: ERenderIndirectLightMode.SCREEN_SPACE },
  // Draws opaque depth first, so a pixel under stacked walls, decks and trunks is shaded once.
  isDepthPrepassed: true,
  isOcclusionCulled: true,
  // Brightness the weathers and lights author, used in linear lighting.
  lightLevel: ERenderLightLevel.AUTHORED,
  // Soft lamp shadows of the extended engine.
  lights: { ...DEFAULT_RENDER_LIGHTS_SETTINGS, shadowFilter: ERenderLightShadowFilter.SOFT },
  // Trees become impostors twice as far as in the engine. Screen area falls with the distance squared and the
  // thresholds are squared, so `r_ssaLOD_A` and `r_ssaLOD_B` are halved.
  lod: {
    ...DEFAULT_RENDER_LOD_SETTINGS,
    ssaA: DEFAULT_RENDER_LOD_SETTINGS.ssaA / 2,
    ssaB: DEFAULT_RENDER_LOD_SETTINGS.ssaB / 2,
  },
  // Marches the terrain over the heights of its details.
  parallax: { ...DEFAULT_RENDER_PARALLAX_SETTINGS, mode: ERenderParallaxMode.OCCLUSION },
  // Wet surfaces build up and dry, with puddles, under the engine's streaks.
  rain: { ...DEFAULT_RENDER_RAIN_SETTINGS, mode: ERenderRainMode.PUDDLES },
  // Half of Enhanced's steps. Surfaces rougher than 0.4, Lumen's limit, reflect the prefiltered sky. When traced, a
  // missed pixel traces every eighth frame, so its reflection refreshes slower for fewer rays.
  reflections: {
    ...DEFAULT_RENDER_REFLECTION_SETTINGS,
    mode: ERenderReflectionMode.SCREEN_SPACE,
    steps: 48,
    traceInterval: 8,
    traceRoughness: 0.4,
  },
  // Contact shadows at half the frame's size flicker no more than at full size. Trees sway in the near two cascades
  // alone, redrawn 30 times a second.
  shadows: {
    ...DEFAULT_RENDER_SHADOW_SETTINGS,
    contact: { ...DEFAULT_RENDER_CONTACT_SHADOW_SETTINGS, mode: ERenderContactShadowMode.SCREEN_SPACE },
    swayCascades: 2,
    swayRates: [30, 30, 15, 15],
  },
  // Hex tiling, so no repeat of the ground lines up with the next.
  terrain: { ...DEFAULT_RENDER_TERRAIN_SETTINGS, tiling: ERenderTerrainTiling.HEX_TILING },
  textureFiltering: ERenderTextureFiltering.ANISOTROPIC16,
  // Engine's full quality, `texture_lod 0`, as the extended engine's extreme preset sets it.
  textureLod: 0,
  // The sun has the atmosphere's colour alone at the physical light level.
  sunTint: 0,
  // Keeps the scene in linear light and tonemaps once at the viewport's size, as an upscaler needs.
  tonemap: ERenderTonemapMode.OUTPUT,
  upscaling: DEFAULT_RENDER_UPSCALING_SETTINGS,
  // One froxel volume for the sun and every lamp, to 80 m, replaces the engine's shafts.
  volumetric: { ...DEFAULT_RENDER_VOLUMETRIC_SETTINGS, distance: 80, mode: ERenderVolumetricMode.FROXELS },
  water: { ...DEFAULT_RENDER_WATER_SETTINGS, mode: ERenderWaterMode.REFRACTIVE },
};

/**
 * Tool's look at its best, without ray reconstruction and traced occlusion.
 *
 * No quality is set past a cheaper value measured to look the same across levels, times and weathers.
 */
const ENHANCED_PRESET: IRenderFeatureSettings = {
  ...BASE_PRESET,
  ambientOcclusion: {
    ...BASE_PRESET.ambientOcclusion,
    gtao: { slices: 4, steps: 3 },
    rtao: { rays: 2 },
    vbao: { ...BASE_PRESET.ambientOcclusion.vbao, steps: 8 },
  },
  indirectLight: { ...BASE_PRESET.indirectLight, steps: 2 },
  // Grass to 300 m, casting its own shadows in the sun's three nearest cascades, to 75 m.
  grass: { ...BASE_PRESET.grass, radius: 300, shadowCascades: 3 },
  parallax: { ...BASE_PRESET.parallax, steps: 32 },
  // Drops bend the scene behind them and ring the water and puddles they land in.
  rain: { ...BASE_PRESET.rain, drops: ERenderRainDropsMode.REFRACTIVE_DROPS },
  // Traced at the frame's full size up to the default roughness, every frame on a GPU that traces rays.
  reflections: {
    ...BASE_PRESET.reflections,
    isTraced: true,
    probe: ERenderReflectionProbeResolution.R1024,
    steps: 96,
    traceInterval: 1,
    traceRoughness: DEFAULT_RENDER_REFLECTION_SETTINGS.traceRoughness,
    traceSize: ERenderTraceSize.FULL,
  },
  shadows: {
    ...BASE_PRESET.shadows,
    contact: { ...BASE_PRESET.shadows.contact, lights: RENDER_MAX_CONTACT_SHADOW_LIGHTS, steps: 32 },
    filter: RENDER_MAX_SHADOW_FILTER,
    resolution: 4096,
    swayCascades: DEFAULT_RENDER_SHADOW_SETTINGS.swayCascades,
    // Every cascade sways, the near two redrawn 60 times a second and the far two 30, as the game's Ultra does.
    swayRates: [60, 60, 30, 30],
  },
  volumetric: { ...BASE_PRESET.volumetric, distance: 200 },
};

/**
 * Responsiveness before looks: the engine's modes, with the costly passes off.
 */
const EDITING_PRESET: IRenderFeatureSettings = {
  ambientOcclusion: { ...DEFAULT_RENDER_AMBIENT_OCCLUSION_SETTINGS, isEnabled: false },
  antialiasing: ERenderAntialiasing.NONE,
  camera: DEFAULT_RENDER_CAMERA_SETTINGS,
  colorSpace: ERenderColorSpace.GAMMA,
  debanding: DEFAULT_RENDER_DEBANDING_SETTINGS,
  displayTransform: ERenderDisplayTransform.ENGINE,
  mipChainBloom: DEFAULT_RENDER_ENHANCED_BLOOM_SETTINGS,
  exposure: DEFAULT_RENDER_EXPOSURE_SETTINGS,
  fog: DEFAULT_RENDER_FOG_SETTINGS,
  glass: DEFAULT_RENDER_GLASS_SETTINGS,
  grading: DEFAULT_RENDER_GRADING_SETTINGS,
  grass: { ...DEFAULT_RENDER_GRASS_SETTINGS, isEnabled: false },
  indirectLight: DEFAULT_RENDER_INDIRECT_LIGHT_SETTINGS,
  isDepthPrepassed: false,
  isOcclusionCulled: true,
  // Brightness the weathers and lights author, used in linear lighting.
  lightLevel: ERenderLightLevel.AUTHORED,
  // Lights without shadows cost one pass over the screen, and still show what lights a room.
  lights: { ...DEFAULT_RENDER_LIGHTS_SETTINGS, isShadowed: false },
  lod: DEFAULT_RENDER_LOD_SETTINGS,
  parallax: DEFAULT_RENDER_PARALLAX_SETTINGS,
  rain: DEFAULT_RENDER_RAIN_SETTINGS,
  reflections: DEFAULT_RENDER_REFLECTION_SETTINGS,
  shadows: { ...DEFAULT_RENDER_SHADOW_SETTINGS, isEnabled: false },
  terrain: DEFAULT_RENDER_TERRAIN_SETTINGS,
  textureFiltering: ERenderTextureFiltering.ANISOTROPIC16,
  // Engine's full quality, `texture_lod 0`, as the extended engine's extreme preset sets it.
  textureLod: 0,
  sunTint: 0,
  tonemap: ERenderTonemapMode.COMBINE,
  upscaling: DEFAULT_RENDER_UPSCALING_SETTINGS,
  volumetric: DEFAULT_RENDER_VOLUMETRIC_SETTINGS,
  water: DEFAULT_RENDER_WATER_SETTINGS,
};

/**
 * Feature settings of each preset.
 */
export const RENDER_PRESETS: Readonly<Record<ERenderPreset, IRenderFeatureSettings>> = {
  [ERenderPreset.EDITING]: EDITING_PRESET,
  [ERenderPreset.BASE]: BASE_PRESET,
  [ERenderPreset.ENHANCED]: ENHANCED_PRESET,
};

const RENDER_PRESET_NAMES: Readonly<Record<ERenderPreset, string>> = {
  [ERenderPreset.EDITING]: "Editing",
  [ERenderPreset.BASE]: "Base",
  [ERenderPreset.ENHANCED]: "Enhanced",
};

/**
 * Returns the label of a preset.
 */
export function describeRenderPreset(preset: ERenderPreset): string {
  return RENDER_PRESET_NAMES[preset];
}
