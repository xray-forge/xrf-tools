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

/** Where a level's console profile comes from. */
export enum ELevelConsoleProfileSource {
  /** What the open level's game ships, or the settings' where it ships nothing. */
  GAME = "game",
  /** The settings' exposure, nothing scaled or corrected. */
  SETTINGS = "settings",
  /** What XRF's render presets ship, whatever game is open. */
  XRF = "xrf",
  /** What Anomaly ships, whatever game is open. */
  ANOMALY = "anomaly",
  /** What G.A.M.M.A. ships over Anomaly, whatever game is open. */
  GAMMA = "gamma",
  /** OpenXRay's own defaults, whatever game is open. */
  OPENXRAY = "openxray",
  /** Values of its own, edited by hand. */
  CUSTOM = "custom",
}

/**
 * What the level viewer's console profile is chosen as, kept over runs: where it comes from, and its own values while
 * custom.
 */
export interface ILevelConsoleProfileChoice {
  source: ELevelConsoleProfileSource;
  /** The values a custom console profile draws with. */
  custom: Nullable<ILevelConsoleProfile>;
}

/** The game's own console profile. */
export const DEFAULT_LEVEL_LOOK_CHOICE: ILevelConsoleProfileChoice = {
  custom: null,
  source: ELevelConsoleProfileSource.GAME,
};

/**
 * @param choice - How the console profile is chosen.
 * @param game - The open level's game's console profile, or null where it ships none or none is open.
 * @param exposure - The settings' exposure, whose compensation a built-in console profile keeps, being no console
 * setting.
 * @returns The console profile the level is drawn with.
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
 * @param consoleProfile - A built-in console profile.
 * @param exposure - The settings' exposure.
 * @returns The console profile at the settings' exposure compensation.
 */
function withCompensation(
  consoleProfile: ILevelConsoleProfile,
  exposure: TRenderExposureSettings
): ILevelConsoleProfile {
  return { ...consoleProfile, exposure: { ...consoleProfile.exposure, compensation: exposure.compensation } };
}

/**
 * Reads a stored choice, keeping only what is well formed, so a value from an older run or a hand edit cannot break
 * the viewer.
 *
 * @param stored - What local storage held, parsed.
 * @param exposure - The settings' exposure, for a stored console profile missing some of its own.
 * @returns The choice.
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
  // A console profile kept before the bloom was drawn blooms nothing, as it drew.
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
