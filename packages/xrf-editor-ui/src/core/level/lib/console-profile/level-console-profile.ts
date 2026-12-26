import { EXrayEngine, XrayEngine } from "@xrf/ipc/types/xrf-engine-target";
import { LevelConsoleDefaults } from "@xrf/ipc/types/xrf-level-source";

import { DEFAULT_RENDER_EXPOSURE_SETTINGS } from "@/core/render/lib/settings/choice/render-feature-defaults";
import { TRenderExposureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";

/**
 * Console scales of the weather's light: `r2_sun_lumscale`, `r2_sun_lumscale_hemi` and `r2_sun_lumscale_amb`.
 */
export interface ILevelLightScales {
  sun: number;
  hemi: number;
  ambient: number;
}

/**
 * Corrections of the finished frame by the extended engine's `img_corrections`: `r__exposure`, `r__gamma`,
 * `r__saturation` and `r__color_grading`.
 */
export interface ILevelImageCorrections {
  exposure: number;
  gamma: number;
  saturation: number;
  /** Colour that mid tones are graded towards; black disables the grading. */
  grading: [number, number, number];
}

/**
 * Bloom of the engine: `r2_ls_bloom_threshold`, `r2_ls_bloom_kernel_g` and `r2_ls_bloom_kernel_scale`.
 */
export interface ILevelBloom {
  isEnabled: boolean;
  threshold: number;
  radius: number;
  strength: number;
}

/**
 * Exposure, light scales, bloom and image corrections that the engine's console sets for a level.
 */
export interface ILevelConsoleProfile {
  exposure: TRenderExposureSettings;
  lightScales: ILevelLightScales;
  bloom: ILevelBloom;
  corrections: ILevelImageCorrections;
}

/**
 * Bloom defaults of the vanilla engine, which bloom the whole frame.
 */
export const VANILLA_LEVEL_BLOOM: ILevelBloom = { isEnabled: true, radius: 3, strength: 0.7, threshold: 0.00001 };

/**
 * Bloom defaults of the extended engine, whose threshold of one limits the bloom to the brightest pixels.
 */
export const EXTENDED_LEVEL_BLOOM: ILevelBloom = { ...VANILLA_LEVEL_BLOOM, threshold: 1 };

/**
 * Disabled bloom, used by the settings' own profile.
 */
export const NO_LEVEL_BLOOM: ILevelBloom = { ...VANILLA_LEVEL_BLOOM, isEnabled: false };

/**
 * Light scales of one, the engine's console defaults.
 */
export const NEUTRAL_LEVEL_LIGHT_SCALES: ILevelLightScales = { ambient: 1, hemi: 1, sun: 1 };

/**
 * Corrections that change nothing, the engine's console defaults.
 */
export const NEUTRAL_LEVEL_IMAGE_CORRECTIONS: ILevelImageCorrections = {
  exposure: 1,
  gamma: 1,
  grading: [0, 0, 0],
  saturation: 1,
};

/**
 * Built-in profile from a mod's `default_controls.ltx`: sun scale 2, middle grey 1.5 with a low luminance of 0.5, and a
 * barely visible bloom.
 */
export const ANOMALY_LEVEL_CONSOLE_PROFILE: ILevelConsoleProfile = {
  bloom: { isEnabled: true, radius: 1, strength: 0.05, threshold: 0 },
  corrections: NEUTRAL_LEVEL_IMAGE_CORRECTIONS,
  exposure: { adaptation: 10, amount: 1, compensation: 0, isEnabled: true, lowLuminance: 0.5, middleGray: 1.5 },
  lightScales: { ambient: 1, hemi: 1, sun: 2 },
};

/**
 * Built-in profile from a modpack installer's `modpack_patches/appdata/user.ltx`, which it writes over a fresh profile.
 *
 * Sun scale 2.2, ambient 0.25, middle grey 0.7 with a low luminance of 0.25, saturation 1.05, grading towards a grey of
 * 0.5, and a barely visible bloom.
 */
export const GAMMA_LEVEL_CONSOLE_PROFILE: ILevelConsoleProfile = {
  bloom: ANOMALY_LEVEL_CONSOLE_PROFILE.bloom,
  corrections: { exposure: 1, gamma: 1, grading: [0.5, 0.5, 0.5], saturation: 1.05 },
  exposure: { adaptation: 10, amount: 1, compensation: 0, isEnabled: true, lowLuminance: 0.25, middleGray: 0.7 },
  lightScales: { ambient: 0.25, hemi: 1, sun: 2.2 },
};

/**
 * Profile of XRF's render presets in `rspec_shared.ltx`: hemisphere scale 0.6, ambient 0.1, and middle grey 1.1 with a
 * low luminance of 0.4.
 *
 * The presets set no bloom, so the vanilla engine's applies.
 */
export const XRF_LEVEL_CONSOLE_PROFILE: ILevelConsoleProfile = {
  bloom: VANILLA_LEVEL_BLOOM,
  corrections: NEUTRAL_LEVEL_IMAGE_CORRECTIONS,
  exposure: { adaptation: 0.2, amount: 1, compensation: 0, isEnabled: true, lowLuminance: 0.4, middleGray: 1.1 },
  lightScales: { ambient: 0.1, hemi: 0.6, sun: 1 },
};

/**
 * Built-in profile of an engine's console defaults: default exposure and vanilla bloom, without scales or corrections.
 */
export const OPENXRAY_LEVEL_CONSOLE_PROFILE: ILevelConsoleProfile = {
  bloom: VANILLA_LEVEL_BLOOM,
  corrections: NEUTRAL_LEVEL_IMAGE_CORRECTIONS,
  exposure: DEFAULT_RENDER_EXPOSURE_SETTINGS,
  lightScales: NEUTRAL_LEVEL_LIGHT_SCALES,
};

/**
 * Returns the profile of the settings alone: their exposure, without scales, bloom or corrections.
 */
export function toSettingsLevelConsoleProfile(exposure: TRenderExposureSettings): ILevelConsoleProfile {
  return {
    bloom: NO_LEVEL_BLOOM,
    corrections: NEUTRAL_LEVEL_IMAGE_CORRECTIONS,
    exposure,
    lightScales: NEUTRAL_LEVEL_LIGHT_SCALES,
  };
}

/**
 * Returns the console profile that a game ships.
 *
 * @param defaults - Console defaults of the game, empty when it ships none.
 * @param exposure - Exposure of the settings, which fills in what the game leaves out.
 * @param engine - Engine the level is drawn as, whose bloom fills in what the game leaves out.
 * @returns The console profile.
 */
export function toGameLevelConsoleProfile(
  defaults: LevelConsoleDefaults,
  exposure: TRenderExposureSettings,
  engine: XrayEngine
): ILevelConsoleProfile {
  const [r, g, b] = defaults.colorGrading ?? NEUTRAL_LEVEL_IMAGE_CORRECTIONS.grading;
  const bloom: ILevelBloom = engine === EXrayEngine.EXTENDED ? EXTENDED_LEVEL_BLOOM : VANILLA_LEVEL_BLOOM;

  return {
    bloom: {
      isEnabled: true,
      radius: defaults.bloomRadius ?? bloom.radius,
      strength: defaults.bloomStrength ?? bloom.strength,
      threshold: defaults.bloomThreshold ?? bloom.threshold,
    },
    corrections: {
      exposure: defaults.imageExposure ?? NEUTRAL_LEVEL_IMAGE_CORRECTIONS.exposure,
      gamma: defaults.imageGamma ?? NEUTRAL_LEVEL_IMAGE_CORRECTIONS.gamma,
      grading: [r ?? 0, g ?? 0, b ?? 0],
      saturation: defaults.imageSaturation ?? NEUTRAL_LEVEL_IMAGE_CORRECTIONS.saturation,
    },
    exposure: {
      adaptation: defaults.tonemapAdaptation ?? exposure.adaptation,
      amount: defaults.tonemapAmount ?? exposure.amount,
      compensation: exposure.compensation,
      isEnabled: defaults.isTonemapped ?? exposure.isEnabled,
      lowLuminance: defaults.tonemapLowLuminance ?? exposure.lowLuminance,
      middleGray: defaults.tonemapMiddleGray ?? exposure.middleGray,
    },
    lightScales: {
      ambient: defaults.ambientScale ?? NEUTRAL_LEVEL_LIGHT_SCALES.ambient,
      hemi: defaults.hemiScale ?? NEUTRAL_LEVEL_LIGHT_SCALES.hemi,
      sun: defaults.sunScale ?? NEUTRAL_LEVEL_LIGHT_SCALES.sun,
    },
  };
}
