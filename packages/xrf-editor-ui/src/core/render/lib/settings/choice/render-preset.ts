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
 * The named sets of features: `Editing` responsiveness before looks for the editing tools, `Base` the tool's
 * look with every Enhanced mode at a cheap quality, `Enhanced` the same look at its best, short of ray reconstruction
 * and traced occlusion.
 */
export enum ERenderPreset {
  EDITING = "editing",
  BASE = "base",
  ENHANCED = "enhanced",
}

/** The tool's look: the Enhanced modes over the engine's, each at a quality a modest GPU holds. */
const BASE_PRESET: IRenderFeatureSettings = {
  // VBAO over XeGTAO, which lets light through behind grass and fences.
  ambientOcclusion: {
    ...DEFAULT_RENDER_AMBIENT_OCCLUSION_SETTINGS,
    gtao: { slices: 2, steps: 2 },
    method: ERenderAmbientOcclusionMethod.VBAO,
    rtao: { rays: 2 },
    vbao: { ...DEFAULT_RENDER_AMBIENT_OCCLUSION_SETTINGS.vbao, steps: 5 },
  },
  // The resolve the cut-outs' hashed alpha and the jitter are for.
  antialiasing: ERenderAntialiasing.TAA,
  // No camera effect: each is a look a person chooses (P7).
  camera: DEFAULT_RENDER_CAMERA_SETTINGS,
  // Gamma lighting while linear lighting is built and calibrated.
  colorSpace: ERenderColorSpace.GAMMA,
  // The sky's bands smoothed in its own textures, which leaves the rest of the frame as drawn.
  debanding: { ...DEFAULT_RENDER_DEBANDING_SETTINGS, mode: ERenderDebandingMode.SMOOTHED },
  // What shows linear lighting's frame, where a view lights by it.
  displayTransform: ERenderDisplayTransform.ENGINE,
  mipChainBloom: { ...DEFAULT_RENDER_ENHANCED_BLOOM_SETTINGS, mode: ERenderBloomMode.MIP_CHAIN },
  exposure: DEFAULT_RENDER_EXPOSURE_SETTINGS,
  // The fog thickened low down and the frame's bright parts scattered into it, at four small passes.
  fog: { ...DEFAULT_RENDER_FOG_SETTINGS, mode: ERenderFogMode.HEIGHT },
  // Glass refracting what is behind it.
  glass: { ...DEFAULT_RENDER_GLASS_SETTINGS, mode: ERenderGlassMode.REFRACTIVE },
  grading: DEFAULT_RENDER_GRADING_SETTINGS,
  // The flow-field foliage motion, each tuft stood along its ground's slope, planted out to 150 m rather than the
  // engine's 49 (nearer, its edge shows on the slopes ahead), and shadowed by the contact shadows alone out to 75 m:
  // cards in the cascades cost more than they show.
  grass: {
    ...DEFAULT_RENDER_GRASS_SETTINGS,
    foliage: { ...DEFAULT_RENDER_FOLIAGE_SETTINGS, mode: ERenderFoliageMode.FLOW_FIELD },
    isAligned: true,
    isShadowed: true,
    radius: 150,
    shadowCascades: 0,
    shadowRadius: 75,
  },
  // The light bounced in the occlusion's own search.
  indirectLight: { ...DEFAULT_RENDER_INDIRECT_LIGHT_SETTINGS, mode: ERenderIndirectLightMode.SCREEN_SPACE },
  // The opaque surfaces' depth drawn first, so a pixel under stacked walls, decks and trunks is shaded once.
  isDepthPrepassed: true,
  isOcclusionCulled: true,
  // The weathers' and the lights' own brightness, where the lighting is linear.
  lightLevel: ERenderLightLevel.AUTHORED,
  // Anomaly's soft shadows for the lights.
  lights: { ...DEFAULT_RENDER_LIGHTS_SETTINGS, shadowFilter: ERenderLightShadowFilter.SOFT },
  // Trees stand in as impostors twice as far as the engine's: a clump's screen area falls with its distance squared
  // and the thresholds are squared, so half the engine's `r_ssaLOD_A` and `r_ssaLOD_B`.
  lod: {
    ...DEFAULT_RENDER_LOD_SETTINGS,
    ssaA: DEFAULT_RENDER_LOD_SETTINGS.ssaA / 2,
    ssaB: DEFAULT_RENDER_LOD_SETTINGS.ssaB / 2,
  },
  // The terrain marched over its details' heights.
  parallax: { ...DEFAULT_RENDER_PARALLAX_SETTINGS, mode: ERenderParallaxMode.OCCLUSION },
  // Wet surfaces that build up and dry, and puddles, under the engine's streaks.
  rain: { ...DEFAULT_RENDER_RAIN_SETTINGS, mode: ERenderRainMode.PUDDLES },
  // What the frame shows reflected where a ray meets it, the cube elsewhere, over half the walk; traced only below a
  // roughness of 0.4, as Lumen traces, the rougher reflecting the prefiltered sky. Once traced, a missed pixel traces
  // every eighth frame, its reflection refreshing slower for fewer rays a frame.
  reflections: {
    ...DEFAULT_RENDER_REFLECTION_SETTINGS,
    mode: ERenderReflectionMode.SCREEN_SPACE,
    steps: 48,
    traceInterval: 8,
    traceRoughness: 0.4,
  },
  // Contact shadows under the cascades at half the frame's size, which flickered no more than the full size; the trees
  // swaying in the near two cascades alone, redrawn thirty times a second.
  shadows: {
    ...DEFAULT_RENDER_SHADOW_SETTINGS,
    contact: { ...DEFAULT_RENDER_CONTACT_SHADOW_SETTINGS, mode: ERenderContactShadowMode.SCREEN_SPACE },
    swayCascades: 2,
    swayRates: [30, 30, 15, 15],
  },
  // The terrain's details hex tiled, so no repeat of the ground lines up with the next.
  terrain: { ...DEFAULT_RENDER_TERRAIN_SETTINGS, tiling: ERenderTerrainTiling.HEX_TILING },
  textureFiltering: ERenderTextureFiltering.ANISOTROPIC16,
  // The engine's full quality, `texture_lod 0`, as Anomaly's extreme preset sets it.
  textureLod: 0,
  // The physical light levels' sun in the atmosphere's colour alone.
  sunTint: 0,
  // The scene held as linear light and tonemapped once at the viewport's size, as an upscaler wants it.
  tonemap: ERenderTonemapMode.OUTPUT,
  upscaling: DEFAULT_RENDER_UPSCALING_SETTINGS,
  // The sun and every lamp scattered in one froxel volume, in the engine's shafts' place, out to 80 m.
  volumetric: { ...DEFAULT_RENDER_VOLUMETRIC_SETTINGS, distance: 80, mode: ERenderVolumetricMode.FROXELS },
  water: { ...DEFAULT_RENDER_WATER_SETTINGS, mode: ERenderWaterMode.REFRACTIVE },
};

/**
 * The tool's look at its best, short of ray reconstruction and traced occlusion, no quality set past a cheaper
 * value measured to look the same across levels, times and weathers.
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
  // Grass planted to 300 m, casting its own shadows in the sun's three nearest cascades out to 75 m.
  grass: { ...BASE_PRESET.grass, radius: 300, shadowCascades: 3 },
  parallax: { ...BASE_PRESET.parallax, steps: 32 },
  // Drops bending the scene behind them, their landings ringing the water and the puddles.
  rain: { ...BASE_PRESET.rain, drops: ERenderRainDropsMode.REFRACTIVE_DROPS },
  // Traced at the frame's size up to the default roughness, and where the GPU traces rays every frame, the grass
  // reflected too.
  reflections: {
    ...BASE_PRESET.reflections,
    isGrassReflected: true,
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
    // Every cascade swaying, the near two sixty times a second and the far two thirty, as the game's Ultra sways them.
    swayRates: [60, 60, 30, 30],
  },
  volumetric: { ...BASE_PRESET.volumetric, distance: 200 },
};

/** Responsiveness before looks for the editing tools: the engine's modes, the costly passes off. */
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
  // The weathers' and the lights' own brightness, where the lighting is linear.
  lightLevel: ERenderLightLevel.AUTHORED,
  // Unshadowed, the lights cost a pass over the screen: an editor keeps seeing what lights a room.
  lights: { ...DEFAULT_RENDER_LIGHTS_SETTINGS, isShadowed: false },
  lod: DEFAULT_RENDER_LOD_SETTINGS,
  parallax: DEFAULT_RENDER_PARALLAX_SETTINGS,
  rain: DEFAULT_RENDER_RAIN_SETTINGS,
  reflections: DEFAULT_RENDER_REFLECTION_SETTINGS,
  shadows: { ...DEFAULT_RENDER_SHADOW_SETTINGS, isEnabled: false },
  terrain: DEFAULT_RENDER_TERRAIN_SETTINGS,
  textureFiltering: ERenderTextureFiltering.ANISOTROPIC16,
  // The engine's full quality, `texture_lod 0`, as Anomaly's extreme preset sets it.
  textureLod: 0,
  sunTint: 0,
  tonemap: ERenderTonemapMode.COMBINE,
  upscaling: DEFAULT_RENDER_UPSCALING_SETTINGS,
  volumetric: DEFAULT_RENDER_VOLUMETRIC_SETTINGS,
  water: DEFAULT_RENDER_WATER_SETTINGS,
};

/** What each preset sets every feature to. */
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
 * @param preset - A renderer preset.
 * @returns Its name as the settings say it.
 */
export function describeRenderPreset(preset: ERenderPreset): string {
  return RENDER_PRESET_NAMES[preset];
}
