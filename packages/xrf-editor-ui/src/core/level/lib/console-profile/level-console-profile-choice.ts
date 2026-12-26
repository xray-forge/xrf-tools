import { isRecord, Nullable } from "@xrf/types";

import {
  ANOMALY_LEVEL_CONSOLE_PROFILE,
  GAMMA_LEVEL_CONSOLE_PROFILE,
  ILevelConsoleProfile,
  ILevelImageCorrections,
  ILevelLightScales,
  NEUTRAL_LEVEL_IMAGE_CORRECTIONS,
  NEUTRAL_LEVEL_LIGHT_SCALES,
  NO_LEVEL_BLOOM,
  OPENXRAY_LEVEL_CONSOLE_PROFILE,
  toSettingsLevelConsoleProfile,
  XRF_LEVEL_CONSOLE_PROFILE,
} from "@/core/level/lib/console-profile/level-console-profile";
import { TRenderExposureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";

/**
 * Source of a level's console profile.
 */
export enum ELevelConsoleProfileSource {
  /** Profile of the open level's game, or the settings' while its defaults are not available. */
  GAME = "game",
  /** Exposure of the settings, without scales, bloom or corrections. */
  SETTINGS = "settings",
  /** Profile of XRF's render presets, regardless of the open game. */
  XRF = "xrf",
  /** Built-in mod profile, regardless of the open game. */
  ANOMALY = "anomaly",
  /** Built-in modpack profile, regardless of the open game. */
  GAMMA = "gamma",
  /** Built-in engine defaults, regardless of the open game. */
  OPENXRAY = "openxray",
  /** Values edited by hand. */
  CUSTOM = "custom",
}

/**
 * Stored choice of the level viewer's console profile.
 */
export interface ILevelConsoleProfileChoice {
  source: ELevelConsoleProfileSource;
  /** Values of the custom profile, or null before one is edited. */
  custom: Nullable<ILevelConsoleProfile>;
}

/**
 * Default choice, the profile of the open level's game.
 */
export const DEFAULT_LEVEL_LOOK_CHOICE: ILevelConsoleProfileChoice = {
  custom: null,
  source: ELevelConsoleProfileSource.GAME,
};

/**
 * Resolves the console profile a level is drawn with.
 *
 * @param choice - Chosen source and custom values.
 * @param game - Profile of the open level's game, or null when there is none.
 * @param exposure - Exposure of the settings. Built-in profiles keep its compensation, which no console command sets.
 * @returns The console profile.
 */
export function resolveLevelConsoleProfile(
  choice: ILevelConsoleProfileChoice,
  game: Nullable<ILevelConsoleProfile>,
  exposure: TRenderExposureSettings
): ILevelConsoleProfile {
  switch (choice.source) {
    case ELevelConsoleProfileSource.CUSTOM:
      return choice.custom ?? game ?? toSettingsLevelConsoleProfile(exposure);

    case ELevelConsoleProfileSource.GAME:
      return game ?? toSettingsLevelConsoleProfile(exposure);

    case ELevelConsoleProfileSource.SETTINGS:
      return toSettingsLevelConsoleProfile(exposure);

    case ELevelConsoleProfileSource.XRF:
      return withCompensation(XRF_LEVEL_CONSOLE_PROFILE, exposure);

    case ELevelConsoleProfileSource.ANOMALY:
      return withCompensation(ANOMALY_LEVEL_CONSOLE_PROFILE, exposure);

    case ELevelConsoleProfileSource.GAMMA:
      return withCompensation(GAMMA_LEVEL_CONSOLE_PROFILE, exposure);

    case ELevelConsoleProfileSource.OPENXRAY:
      return withCompensation(OPENXRAY_LEVEL_CONSOLE_PROFILE, exposure);
  }
}

/**
 * Returns a built-in profile with the exposure compensation of the settings.
 */
function withCompensation(
  consoleProfile: ILevelConsoleProfile,
  exposure: TRenderExposureSettings
): ILevelConsoleProfile {
  return { ...consoleProfile, exposure: { ...consoleProfile.exposure, compensation: exposure.compensation } };
}

/**
 * Reads a stored choice and drops malformed values.
 *
 * @param stored - Parsed stored value.
 * @param exposure - Exposure of the settings, which fills in values missing from a stored profile.
 * @returns The choice; a custom source without values becomes the game's.
 */
export function toLevelConsoleProfileChoice(
  stored: unknown,
  exposure: TRenderExposureSettings
): ILevelConsoleProfileChoice {
  if (!isRecord(stored)) {
    return DEFAULT_LEVEL_LOOK_CHOICE;
  }

  const source: ELevelConsoleProfileSource = Object.values(ELevelConsoleProfileSource).includes(
    stored.source as ELevelConsoleProfileSource
  )
    ? (stored.source as ELevelConsoleProfileSource)
    : ELevelConsoleProfileSource.GAME;
  const custom: Nullable<ILevelConsoleProfile> = isRecord(stored.custom)
    ? toLevelConsoleProfile(stored.custom, exposure)
    : null;

  return {
    custom,
    source: source === ELevelConsoleProfileSource.CUSTOM && !custom ? ELevelConsoleProfileSource.GAME : source,
  };
}

function toLevelConsoleProfile(
  stored: Record<string, unknown>,
  exposure: TRenderExposureSettings
): ILevelConsoleProfile {
  const storedExposure: Record<string, unknown> = isRecord(stored.exposure) ? stored.exposure : {};
  const scales: Record<string, unknown> = isRecord(stored.lightScales) ? stored.lightScales : {};
  const corrections: Record<string, unknown> = isRecord(stored.corrections) ? stored.corrections : {};
  const grading: Array<unknown> = Array.isArray(corrections.grading) ? corrections.grading : [];
  // A stored profile without bloom values draws no bloom.
  const bloom: Record<string, unknown> = isRecord(stored.bloom) ? stored.bloom : {};

  return {
    bloom: {
      isEnabled: typeof bloom.isEnabled === "boolean" ? bloom.isEnabled : NO_LEVEL_BLOOM.isEnabled,
      radius: toNumber(bloom.radius, NO_LEVEL_BLOOM.radius),
      strength: toNumber(bloom.strength, NO_LEVEL_BLOOM.strength),
      threshold: toNumber(bloom.threshold, NO_LEVEL_BLOOM.threshold),
    },
    corrections: {
      exposure: toNumber(corrections.exposure, NEUTRAL_LEVEL_IMAGE_CORRECTIONS.exposure),
      gamma: toNumber(corrections.gamma, NEUTRAL_LEVEL_IMAGE_CORRECTIONS.gamma),
      grading: [toNumber(grading[0], 0), toNumber(grading[1], 0), toNumber(grading[2], 0)],
      saturation: toNumber(corrections.saturation, NEUTRAL_LEVEL_IMAGE_CORRECTIONS.saturation),
    } satisfies ILevelImageCorrections,
    exposure: {
      adaptation: toNumber(storedExposure.adaptation, exposure.adaptation),
      amount: toNumber(storedExposure.amount, exposure.amount),
      compensation: toNumber(storedExposure.compensation, exposure.compensation),
      isEnabled: typeof storedExposure.isEnabled === "boolean" ? storedExposure.isEnabled : exposure.isEnabled,
      lowLuminance: toNumber(storedExposure.lowLuminance, exposure.lowLuminance),
      middleGray: toNumber(storedExposure.middleGray, exposure.middleGray),
    },
    lightScales: {
      ambient: toNumber(scales.ambient, NEUTRAL_LEVEL_LIGHT_SCALES.ambient),
      hemi: toNumber(scales.hemi, NEUTRAL_LEVEL_LIGHT_SCALES.hemi),
      sun: toNumber(scales.sun, NEUTRAL_LEVEL_LIGHT_SCALES.sun),
    } satisfies ILevelLightScales,
  };
}

function toNumber(value: unknown, fallback: number): number {
  return typeof value === "number" && Number.isFinite(value) ? value : fallback;
}
