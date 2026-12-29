import {
  ERenderAntialiasing,
  RenderAntialiasing,
  RenderColorSpace,
  RenderDisplayTransform,
  RenderLightLevel,
} from "@xrf/ipc/types/xrf-renderer-contract";
import { isRecord, Nullable } from "@xrf/types";

import { ILevelViewOptions } from "@/core/level/lib/view/level-view-options";
import { isSameRenderFeature, toRenderFeatureChoice } from "@/core/render/lib/settings/choice/render-feature-choice";
import { IRenderFeatureOverrides } from "@/core/render/lib/settings/choice/render-feature-overrides";
import {
  IRenderFeatureSettings,
  TRenderAmbientOcclusionSettings,
  TRenderCameraSettings,
  TRenderDebandingSettings,
  TRenderFogSettings,
  TRenderFoliageSettings,
  TRenderGlassSettings,
  TRenderGradingSettings,
  TRenderGrassSettings,
  TRenderIndirectLightSettings,
  TRenderLightsSettings,
  TRenderMipChainBloomSettings,
  TRenderParallaxSettings,
  TRenderRainSettings,
  TRenderReflectionSettings,
  TRenderShadowSettings,
  TRenderTerrainSettings,
  TRenderUpscalingSettings,
  TRenderVolumetricSettings,
  TRenderWaterSettings,
} from "@/core/render/lib/settings/choice/render-feature-settings";
import {
  ERenderResolution,
  RENDER_OUTPUT_SCALES,
  RENDER_RESOLUTIONS,
} from "@/core/render/lib/settings/device/render-resolution";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

/**
 * Shadow settings a level view may override.
 */
export type TLevelShadowOptions = Pick<
  TRenderShadowSettings,
  "bias" | "blend" | "cascades" | "contact" | "filter" | "resolution" | "sunRate" | "swayCascades" | "swayRates"
>;

/**
 * Ambient occlusion settings a level view may override.
 */
export type TLevelAmbientOcclusionOptions = Pick<
  TRenderAmbientOcclusionSettings,
  "gtao" | "method" | "plantStrength" | "radius" | "rtao" | "strength" | "vbao"
>;

/**
 * Indirect light settings a level view may override.
 */
export type TLevelIndirectLightOptions = TRenderIndirectLightSettings;

/**
 * Reflection settings a level view may override.
 */
export type TLevelReflectionOptions = TRenderReflectionSettings;

/**
 * Rain settings a level view may override.
 */
export type TLevelRainOptions = TRenderRainSettings;

/**
 * Fog settings a level view may override.
 */
export type TLevelFogOptions = TRenderFogSettings;

/**
 * Sky debanding settings a level view may override.
 */
export type TLevelDebandingOptions = TRenderDebandingSettings;

/**
 * Glass settings a level view may override.
 */
export type TLevelGlassOptions = TRenderGlassSettings;

/**
 * Grading settings of linear lighting a level view may override.
 */
export type TLevelGradingOptions = TRenderGradingSettings;

/**
 * Volumetric lighting settings a level view may override.
 */
export type TLevelVolumetricOptions = TRenderVolumetricSettings;

/**
 * Parallax settings a level view may override; the shading toggle turns parallax off.
 */
export type TLevelParallaxOptions = TRenderParallaxSettings;

/**
 * Terrain settings a level view may override.
 */
export type TLevelTerrainOptions = TRenderTerrainSettings;

/**
 * Camera effects a level view may override, including the focus distance that a pick sets.
 */
export type TLevelCameraOptions = TRenderCameraSettings;

/**
 * Converts the depth of a pick to a focus distance.
 *
 * @param depth - Distance from the camera to the picked point, in metres.
 * @returns The distance rounded to a centimetre, within the renderer's limits.
 */
export function toLevelFocusDistance(depth: number): number {
  const { max, min } = RENDER_FEATURE_SCHEMA.camera.focusDistance;

  return Math.min(max, Math.max(min, Math.round(depth * 100) / 100));
}

/**
 * Bloom mode and mip-chain bloom settings a level view may override.
 */
export type TLevelMipChainBloomOptions = TRenderMipChainBloomSettings;

/**
 * Grass settings a level view may override.
 */
export type TLevelGrassOptions = Pick<
  TRenderGrassSettings,
  | "density"
  | "height"
  | "isAligned"
  | "isShadowed"
  | "radius"
  | "shadowCascades"
  | "shadowRadius"
  | "shadowStrength"
  | "slopeLimit"
> & {
  /** Foliage settings the view has changed; the others follow the settings. */
  foliage: Partial<TRenderFoliageSettings>;
};

/**
 * Water settings a level view may override; a toolbar toggle controls whether water is drawn.
 */
export type TLevelWaterOptions = Omit<TRenderWaterSettings, "isEnabled">;

/**
 * Light settings a level view may override.
 */
export type TLevelLightsOptions = Pick<
  TRenderLightsSettings,
  "falloff" | "isLevelLights" | "isShadowed" | "isVolumetric" | "shafts" | "shaftStrength"
>;

/**
 * Output resolution and scale of a level view, each optional over the settings.
 */
export type TLevelOutputOptions = Partial<{ resolution: ERenderResolution; scale: number }>;

/**
 * Overrides of the renderer's settings by a level view; unset values follow the settings.
 */
export interface ILevelFeatureOptions {
  ambientOcclusion: Partial<TLevelAmbientOcclusionOptions>;
  grass: Partial<TLevelGrassOptions>;
  /** Indirect light, turned off by its mode rather than a toolbar toggle. */
  indirectLight: Partial<TLevelIndirectLightOptions>;
  lights: Partial<TLevelLightsOptions>;
  /** Reflections, turned off by their mode rather than a toolbar toggle. */
  reflections: Partial<TLevelReflectionOptions>;
  /** Rain wetness, turned off by its mode rather than a toolbar toggle. */
  rain: Partial<TLevelRainOptions>;
  /** Fog drawing beyond the weather's keys, controlled by its mode rather than the fog toggle. */
  fog: Partial<TLevelFogOptions>;
  /** Sky debanding, turned off by its mode rather than a toolbar toggle. */
  debanding: Partial<TLevelDebandingOptions>;
  /** Glass, controlled by its mode rather than a toolbar toggle. */
  glass: Partial<TLevelGlassOptions>;
  /** Grading of linear lighting, applied before the display transform. */
  grading: Partial<TLevelGradingOptions>;
  /** Volumetric lighting, controlled by its mode rather than a toolbar toggle. */
  volumetric: Partial<TLevelVolumetricOptions>;
  /** Surface parallax, which the shading toggle turns off. */
  parallax: Partial<TLevelParallaxOptions>;
  /** Terrain detail tiling, controlled by its mode rather than a toolbar toggle. */
  terrain: Partial<TLevelTerrainOptions>;
  /** Bloom mode and mip-chain bloom strengths, controlled by the mode rather than a toolbar toggle. */
  mipChainBloom: Partial<TLevelMipChainBloomOptions>;
  /** Camera effects, each with its own switch. */
  camera: Partial<TLevelCameraOptions>;
  /** Antialiasing mode while the settings enable antialiasing, or null for the settings' mode. */
  antialiasing: Nullable<RenderAntialiasing>;
  /** Lighting colour space, the engine's display values or linear light, or null for the settings'. */
  colorSpace: Nullable<RenderColorSpace>;
  /**
   * Display transform of linear lighting, or null for the settings'.
   */
  displayTransform: Nullable<RenderDisplayTransform>;
  /** Brightness level of linear lighting's sources, or null for the settings'. */
  lightLevel: Nullable<RenderLightLevel>;
  /**
   * Share of the weather's sun colour kept in the sun's hue at physical light levels, or null for the settings'.
   */
  sunTint: Nullable<number>;
  /** Upscaling, which draws the view smaller than its viewport. */
  upscaling: Partial<TRenderUpscalingSettings>;
  /** Output resolution, and the scale used by an automatic one. */
  output: TLevelOutputOptions;
  shadows: Partial<TLevelShadowOptions>;
  water: Partial<TLevelWaterOptions>;
}

/**
 * Antialiasing modes a view can choose; the toolbar toggle turns antialiasing off.
 */
export const LEVEL_ANTIALIASING_MODES: ReadonlyArray<RenderAntialiasing> = Object.values(ERenderAntialiasing).filter(
  (mode: RenderAntialiasing) => mode !== ERenderAntialiasing.NONE
);

/**
 * Table with every key of a group, so the compiler rejects a missing key, which would never be stored.
 */
type TKeyTable<T> = { readonly [P in keyof Required<T>]: true };

/**
 * Feature groups a view may override that have a toolbar toggle.
 */
export type TLevelFeatureKey = "ambientOcclusion" | "grass" | "lights" | "shadows" | "water";

/**
 * Feature groups without a toolbar toggle, where a view may override every setting.
 */
export type TLevelModeFeatureKey =
  | "camera"
  | "debanding"
  | "mipChainBloom"
  | "fog"
  | "glass"
  | "grading"
  | "indirectLight"
  | "parallax"
  | "rain"
  | "reflections"
  | "terrain"
  | "volumetric";

/**
 * Settings of each group that a stored view keeps.
 */
const LEVEL_GROUP_KEYS: {
  readonly [K in TLevelFeatureKey | TLevelModeFeatureKey]: TKeyTable<ILevelFeatureOptions[K]>;
} = {
  ambientOcclusion: {
    gtao: true,
    method: true,
    plantStrength: true,
    radius: true,
    rtao: true,
    strength: true,
    vbao: true,
  },
  grass: {
    density: true,
    foliage: true,
    height: true,
    isAligned: true,
    isShadowed: true,
    radius: true,
    shadowCascades: true,
    shadowRadius: true,
    shadowStrength: true,
    slopeLimit: true,
  },
  lights: {
    falloff: true,
    isLevelLights: true,
    isShadowed: true,
    isVolumetric: true,
    shafts: true,
    shaftStrength: true,
  },
  shadows: {
    bias: true,
    blend: true,
    cascades: true,
    contact: true,
    filter: true,
    resolution: true,
    sunRate: true,
    swayCascades: true,
    swayRates: true,
  },
  water: {
    distortion: true,
    refractive: true,
    isDistorted: true,
    isSoft: true,
    mode: true,
    reflection: true,
    ripple: true,
    waveHeight: true,
    waveSpeed: true,
  },
  camera: {
    aberrationStrength: true,
    fStop: true,
    focusDistance: true,
    grainSize: true,
    grainStrength: true,
    isAberrated: true,
    isDefocused: true,
    isGrained: true,
    isMotionBlurred: true,
    isVignetted: true,
    motionLimit: true,
    sensorHeight: true,
    shutter: true,
    vignetteStrength: true,
  },
  debanding: { mode: true },
  mipChainBloom: { blur: true, exposure: true, mode: true, sky: true, threshold: true, vibrance: true },
  fog: { density: true, height: true, mode: true, scattering: true, skyColor: true, skyFade: true, sunColor: true },
  glass: { mode: true, refraction: true },
  grading: { contrast: true, saturation: true },
  indirectLight: { intensity: true, mode: true, radius: true, steps: true },
  parallax: {
    blending: true,
    cavity: true,
    height: true,
    isRefined: true,
    isSteep: true,
    mode: true,
    range: true,
    shadow: true,
    steps: true,
    surfaceHeight: true,
    surfaceRange: true,
    surfaceSmoothing: true,
  },
  rain: {
    distance: true,
    dropSquare: true,
    drops: true,
    isReliefFlooded: true,
    mode: true,
    pace: true,
    puddles: true,
    reflectivity: true,
    ringDistance: true,
    ringSize: true,
    ringStrength: true,
    ripples: true,
  },
  reflections: {
    distance: true,
    intensity: true,
    isDryTraced: true,
    isRayBudgeted: true,
    isTraced: true,
    isWaterFullyTraced: true,
    isWaterReflected: true,
    mode: true,
    probe: true,
    reach: true,
    skyGain: true,
    steps: true,
    traceInterval: true,
    traceRoughness: true,
    traceSize: true,
    waterSteps: true,
  },
  terrain: { rotation: true, scale: true, sharpness: true, tiling: true },
  volumetric: { mode: true, intensity: true, anisotropy: true, distance: true },
};

/**
 * Upscaling settings that a stored view keeps.
 */
const LEVEL_UPSCALING_KEYS: TKeyTable<TRenderUpscalingSettings> = {
  dlssPreset: true,
  isRayReconstructed: true,
  rayReconstructionPreset: true,
  scale: true,
  sharpening: true,
};

/**
 * Reads stored overrides of a view.
 *
 * @param stored - Parsed stored value.
 * @returns The overrides within the renderer's bounds, without settings a view may not override.
 */
export function toLevelFeatureOptions(stored: unknown): ILevelFeatureOptions {
  const overrides: IRenderFeatureOverrides = toRenderFeatureChoice({ overrides: stored }).overrides;

  function pick<K extends TLevelFeatureKey | TLevelModeFeatureKey>(key: K): ILevelFeatureOptions[K] {
    const group: Record<string, unknown> = (overrides[key] ?? {}) as Record<string, unknown>;

    return Object.fromEntries(
      Object.keys(LEVEL_GROUP_KEYS[key])
        .filter((it: string) => group[it] !== undefined)
        .map((it: string) => [it, group[it]])
    ) as ILevelFeatureOptions[K];
  }

  const antialiasing: RenderAntialiasing | undefined = overrides.antialiasing;

  return {
    ambientOcclusion: pick("ambientOcclusion"),
    antialiasing: antialiasing && LEVEL_ANTIALIASING_MODES.includes(antialiasing) ? antialiasing : null,
    camera: pick("camera"),
    colorSpace: overrides.colorSpace ?? null,
    debanding: pick("debanding"),
    displayTransform: overrides.displayTransform ?? null,
    mipChainBloom: pick("mipChainBloom"),
    fog: pick("fog"),
    glass: pick("glass"),
    grading: pick("grading"),
    grass: pick("grass"),
    indirectLight: pick("indirectLight"),
    lightLevel: overrides.lightLevel ?? null,
    sunTint: overrides.sunTint ?? null,
    lights: pick("lights"),
    parallax: pick("parallax"),
    rain: pick("rain"),
    reflections: pick("reflections"),
    shadows: pick("shadows"),
    terrain: pick("terrain"),
    upscaling: Object.fromEntries(
      (Object.keys(LEVEL_UPSCALING_KEYS) as Array<keyof TRenderUpscalingSettings>)
        .filter((key) => overrides.upscaling?.[key] !== undefined && overrides.upscaling?.[key] !== null)
        .map((key) => [key, overrides.upscaling?.[key]])
    ),
    // The output is not a renderer setting, so the settings schema does not read it.
    output: toLevelOutputOptions(stored),
    volumetric: pick("volumetric"),
    water: pick("water"),
  };
}

/**
 * Feature group resolved for a view: its values while on, and whether the settings enable it.
 */
export interface ILevelFeatureState<T> {
  value: T;
  isAvailable: boolean;
}

/**
 * Resolves a feature group with a toolbar toggle, merging nested groups by value.
 *
 * @param key - Feature group.
 * @param settings - Settings of every viewport.
 * @param view - Overrides of the view.
 * @param isOn - State of the toolbar toggle, which cannot enable a group the settings disable.
 * @returns The group the view is drawn with.
 */
export function toLevelRendererFeature<K extends TLevelFeatureKey>(
  key: K,
  settings: IRenderFeatureSettings,
  view: ILevelFeatureOptions,
  isOn: boolean
): IRenderFeatureSettings[K] {
  const group: Record<string, unknown> = { ...settings[key] };

  for (const [name, value] of Object.entries(view[key] as Record<string, unknown>)) {
    const base: unknown = group[name];

    group[name] = isRecord(base) && isRecord(value) ? { ...base, ...value } : value;
  }

  return { ...group, isEnabled: settings[key].isEnabled && isOn } as IRenderFeatureSettings[K];
}

/**
 * Resolves a feature group without a toolbar toggle.
 *
 * @param key - Feature group.
 * @param settings - Settings of every viewport.
 * @param view - Overrides of the view.
 * @returns The group the view is drawn with.
 */
export function toLevelModeFeature<K extends TLevelModeFeatureKey>(
  key: K,
  settings: IRenderFeatureSettings,
  view: ILevelFeatureOptions
): IRenderFeatureSettings[K] {
  return { ...settings[key], ...view[key] };
}

/**
 * Toolbar toggles that turn feature groups off; none can enable a group the settings disable.
 */
export type TLevelFeatureToggles = Pick<
  ILevelViewOptions,
  | "isAntialiased"
  | "isDepthPrepassed"
  | "isGrassy"
  | "isLightsVisible"
  | "isOccluded"
  | "isOcclusionCulled"
  | "isShadowed"
  | "isWaterVisible"
>;

/**
 * Toggles that turn no feature off.
 */
export const LEVEL_FEATURE_TOGGLES_ON: Readonly<TLevelFeatureToggles> = {
  isAntialiased: true,
  isDepthPrepassed: true,
  isGrassy: true,
  isLightsVisible: true,
  isOccluded: true,
  isOcclusionCulled: true,
  isShadowed: true,
  isWaterVisible: true,
};

/**
 * Returns whether resetting a feature group would change how the view is drawn.
 *
 * @param key - Feature group.
 * @param settings - Settings of every viewport.
 * @param view - Overrides of the view.
 * @param unset - Overrides the group keeps after the reset, none by default.
 * @returns False also when every override equals the setting it replaces.
 */
export function isLevelFeatureSet<K extends keyof ILevelFeatureOptions & keyof IRenderFeatureSettings>(
  key: K,
  settings: IRenderFeatureSettings,
  view: ILevelFeatureOptions,
  unset: ILevelFeatureOptions[K] = toLevelFeatureOptions(null)[key]
): boolean {
  const after: ILevelFeatureOptions = { ...view, [key]: unset };

  return !isSameRenderFeature(
    key,
    toLevelRendererFeatures(settings, view, LEVEL_FEATURE_TOGGLES_ON)[key],
    toLevelRendererFeatures(settings, after, LEVEL_FEATURE_TOGGLES_ON)[key]
  );
}

/**
 * Removes values from a view's overrides of a feature group, for use as the `unset` of a partial reset.
 *
 * @param group - Overrides of the group.
 * @param keys - Values that follow the settings again.
 * @returns The remaining overrides.
 */
export function withoutLevelFeatureKeys<T extends object>(group: Partial<T>, keys: ReadonlyArray<keyof T>): Partial<T> {
  return Object.fromEntries(Object.entries(group).filter(([key]) => !keys.includes(key as keyof T))) as Partial<T>;
}

/**
 * Resolves every render feature of a view.
 *
 * The level of detail stays as the settings set it; `toLevelRendererLod` applies the view's.
 *
 * @param settings - Settings of every viewport.
 * @param view - Overrides of the view.
 * @param toggles - State of the toolbar toggles.
 * @returns The features the view is drawn with.
 */
export function toLevelRendererFeatures(
  settings: IRenderFeatureSettings,
  view: ILevelFeatureOptions,
  toggles: TLevelFeatureToggles
): IRenderFeatureSettings {
  return {
    ...settings,
    ambientOcclusion: toLevelRendererFeature("ambientOcclusion", settings, view, toggles.isOccluded),
    antialiasing: toLevelRendererAntialiasing(settings.antialiasing, view, toggles.isAntialiased),
    camera: toLevelModeFeature("camera", settings, view),
    colorSpace: view.colorSpace ?? settings.colorSpace,
    debanding: toLevelModeFeature("debanding", settings, view),
    displayTransform: view.displayTransform ?? settings.displayTransform,
    mipChainBloom: toLevelModeFeature("mipChainBloom", settings, view),
    fog: toLevelModeFeature("fog", settings, view),
    glass: toLevelModeFeature("glass", settings, view),
    grading: toLevelModeFeature("grading", settings, view),
    grass: toLevelRendererFeature("grass", settings, view, toggles.isGrassy),
    indirectLight: toLevelModeFeature("indirectLight", settings, view),
    isDepthPrepassed: settings.isDepthPrepassed && toggles.isDepthPrepassed,
    isOcclusionCulled: settings.isOcclusionCulled && toggles.isOcclusionCulled,
    lightLevel: view.lightLevel ?? settings.lightLevel,
    sunTint: view.sunTint ?? settings.sunTint,
    lights: toLevelRendererFeature("lights", settings, view, toggles.isLightsVisible),
    parallax: toLevelModeFeature("parallax", settings, view),
    rain: toLevelModeFeature("rain", settings, view),
    reflections: toLevelModeFeature("reflections", settings, view),
    shadows: toLevelRendererFeature("shadows", settings, view, toggles.isShadowed),
    terrain: toLevelModeFeature("terrain", settings, view),
    upscaling: { ...settings.upscaling, ...view.upscaling },
    volumetric: toLevelModeFeature("volumetric", settings, view),
    water: toLevelRendererFeature("water", settings, view, toggles.isWaterVisible),
  };
}

/**
 * Resolves a feature group for the toolbar.
 *
 * @param key - Feature group.
 * @param settings - Settings of every viewport.
 * @param view - Overrides of the view.
 * @returns The group's values while on, and whether the settings enable it.
 */
export function toLevelFeatureState<K extends TLevelFeatureKey>(
  key: K,
  settings: IRenderFeatureSettings,
  view: ILevelFeatureOptions
): ILevelFeatureState<IRenderFeatureSettings[K]> {
  return { isAvailable: settings[key].isEnabled, value: toLevelRendererFeature(key, settings, view, true) };
}

/**
 * Returns the tooltip of a feature toggle.
 *
 * @param description - Feature state and texts.
 * @param description.label - Feature name, as it starts a sentence.
 * @param description.isPlural - Whether the name is plural, as "Shadows" is.
 * @param description.isAvailable - Whether the settings enable the feature.
 * @param description.isOn - Whether the view has it on.
 * @param description.on - Text while it is on.
 * @param description.off - Text while it is off.
 * @returns The text of the state, or a note that the settings disable the feature.
 */
export function describeLevelFeatureToggle(description: {
  label: string;
  isPlural?: boolean;
  isAvailable: boolean;
  isOn: boolean;
  on: string;
  off: string;
}): string {
  const { label, isPlural = false, isAvailable, isOn, on, off } = description;

  if (!isAvailable) {
    return `${label} ${isPlural ? "are" : "is"} off in Settings, under Rendering`;
  }

  return isOn ? on : off;
}

/**
 * Resolves the antialiasing mode of a view.
 *
 * @param features - Mode of the settings.
 * @param view - Overrides of the view.
 * @param isAntialiased - State of the toolbar toggle, which cannot enable what the settings disable.
 * @returns The mode the view is drawn with.
 */
export function toLevelRendererAntialiasing(
  features: RenderAntialiasing,
  view: ILevelFeatureOptions,
  isAntialiased: boolean
): RenderAntialiasing {
  if (!isAntialiased || features === ERenderAntialiasing.NONE) {
    return ERenderAntialiasing.NONE;
  }

  return view.antialiasing ?? features;
}

/**
 * Resolves the output of a view.
 *
 * @param view - Output overrides of the view.
 * @param resolution - Resolution of the settings.
 * @param scale - Scale of the settings for an automatic resolution.
 * @returns The resolution and scale the view is drawn at.
 */
export function toLevelOutput(
  view: TLevelOutputOptions,
  resolution: ERenderResolution,
  scale: number
): Required<TLevelOutputOptions> {
  return { resolution: view.resolution ?? resolution, scale: view.scale ?? scale };
}

/**
 * Reads the stored output of a view, dropping a resolution or scale the settings do not offer.
 */
function toLevelOutputOptions(stored: unknown): TLevelOutputOptions {
  const output: Record<string, unknown> =
    (stored as { output?: Record<string, unknown> } | null | undefined)?.output ?? {};
  const resolution: ERenderResolution | undefined = RENDER_RESOLUTIONS.find((it) => it === output.resolution);
  const scale: unknown = output.scale;
  const isScale: boolean =
    typeof scale === "number" && scale >= RENDER_OUTPUT_SCALES.min && scale <= RENDER_OUTPUT_SCALES.max;

  return {
    ...(resolution ? { resolution } : {}),
    ...(isScale ? { scale: scale as number } : {}),
  };
}
