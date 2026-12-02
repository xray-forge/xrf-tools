import { ILevelConsoleProfile } from "@/core/level/lib/console-profile/level-console-profile";
import { IRenderSliderSetting } from "@/core/render/lib/features/render-setting";
import { RENDER_EXPOSURE_SETTINGS } from "@/core/render/lib/features/tone/render-exposure-choices";
import { TRenderExposureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { ELevelConsoleFieldOff } from "@/tools/level-viewer/lib/console-profile/level-console-field-off";

/** One number of the console profile a slider sets. */
export interface ILevelConsoleField {
  label: string;
  /** What leaves it off, where anything does. */
  offUnder?: ELevelConsoleFieldOff;
  min: number;
  max: number;
  step: number;
  /** How it reads, in hundredths where it says nothing. */
  format?: (value: number) => string;
  read: (consoleProfile: ILevelConsoleProfile) => number;
  write: (consoleProfile: ILevelConsoleProfile, value: number) => ILevelConsoleProfile;
}

/**
 * @param key - One of the engine meter's values, a setting the settings declare too.
 * @returns Its slider over the console profile, worded, bounded and read as the setting's declaration says.
 */
function toMeterField(key: "adaptation" | "amount" | "lowLuminance" | "middleGray"): ILevelConsoleField {
  const setting = RENDER_EXPOSURE_SETTINGS[key] as IRenderSliderSetting<TRenderExposureSettings>;

  return {
    format: setting.format,
    label: setting.label,
    max: setting.limits.max,
    min: setting.limits.min,
    offUnder: ELevelConsoleFieldOff.PHYSICAL_LIGHT,
    read: (consoleProfile) => consoleProfile.exposure[key],
    step: setting.limits.step,
    write: (consoleProfile, value) => ({ ...consoleProfile, exposure: { ...consoleProfile.exposure, [key]: value } }),
  };
}

/** The engine meter's sliders, which only gamma lighting reads: linear lighting meters by histogram. */
export const LEVEL_CONSOLE_TONEMAP_FIELDS: ReadonlyArray<ILevelConsoleField> = [
  toMeterField("amount"),
  toMeterField("middleGray"),
  toMeterField("lowLuminance"),
  toMeterField("adaptation"),
];

/**
 * The light's scales: the sun's and the flat ambient's, which the physical light levels light by the atmosphere in
 * place of, and the hemisphere's.
 */
export const LEVEL_CONSOLE_LIGHT_SCALE_FIELDS: ReadonlyArray<ILevelConsoleField> = [
  {
    label: "Sun",
    offUnder: ELevelConsoleFieldOff.PHYSICAL_LEVELS,
    max: 4,
    min: 0,
    read: (consoleProfile) => consoleProfile.lightScales.sun,
    step: 0.05,
    write: (consoleProfile, sun) => ({ ...consoleProfile, lightScales: { ...consoleProfile.lightScales, sun } }),
  },
  {
    label: "Hemisphere",
    max: 4,
    min: 0,
    read: (consoleProfile) => consoleProfile.lightScales.hemi,
    step: 0.05,
    write: (consoleProfile, hemi) => ({ ...consoleProfile, lightScales: { ...consoleProfile.lightScales, hemi } }),
  },
  {
    label: "Ambient",
    offUnder: ELevelConsoleFieldOff.PHYSICAL_LEVELS,
    max: 4,
    min: 0,
    read: (consoleProfile) => consoleProfile.lightScales.ambient,
    step: 0.05,
    write: (consoleProfile, ambient) => ({
      ...consoleProfile,
      lightScales: { ...consoleProfile.lightScales, ambient },
    }),
  },
];

/** The engine bloom's sliders, which the enhanced bloom's replace; its threshold named apart from the enhanced one's. */
export const LEVEL_CONSOLE_BLOOM_FIELDS: ReadonlyArray<ILevelConsoleField> = [
  {
    label: "Engine threshold",
    max: 1,
    min: 0,
    read: (consoleProfile) => consoleProfile.bloom.threshold,
    step: 0.01,
    write: (consoleProfile, threshold) => ({ ...consoleProfile, bloom: { ...consoleProfile.bloom, threshold } }),
  },
  {
    label: "Radius",
    max: 7,
    min: 1,
    read: (consoleProfile) => consoleProfile.bloom.radius,
    step: 0.1,
    write: (consoleProfile, radius) => ({ ...consoleProfile, bloom: { ...consoleProfile.bloom, radius } }),
  },
  {
    label: "Strength",
    max: 2,
    min: 0.05,
    read: (consoleProfile) => consoleProfile.bloom.strength,
    step: 0.05,
    write: (consoleProfile, strength) => ({ ...consoleProfile, bloom: { ...consoleProfile.bloom, strength } }),
  },
];

/** The engine's corrections of the finished frame, `img_corrections`. */
export const LEVEL_CONSOLE_IMAGE_FIELDS: ReadonlyArray<ILevelConsoleField> = [
  {
    label: "Exposure",
    max: 4,
    min: 0.5,
    read: (consoleProfile) => consoleProfile.corrections.exposure,
    step: 0.05,
    write: (consoleProfile, exposure) => ({
      ...consoleProfile,
      corrections: { ...consoleProfile.corrections, exposure },
    }),
  },
  {
    label: "Gamma",
    max: 2.2,
    min: 0.5,
    read: (consoleProfile) => consoleProfile.corrections.gamma,
    step: 0.05,
    write: (consoleProfile, gamma) => ({ ...consoleProfile, corrections: { ...consoleProfile.corrections, gamma } }),
  },
  {
    label: "Saturation",
    max: 2,
    min: 0,
    read: (consoleProfile) => consoleProfile.corrections.saturation,
    step: 0.05,
    write: (consoleProfile, saturation) => ({
      ...consoleProfile,
      corrections: { ...consoleProfile.corrections, saturation },
    }),
  },
  ...(["Grading red", "Grading green", "Grading blue"] as const).map(
    (label: string, channel: number): ILevelConsoleField => ({
      label,
      max: 1,
      min: 0,
      read: (consoleProfile) => consoleProfile.corrections.grading[channel] ?? 0,
      step: 0.01,
      write: (consoleProfile, value) => {
        const grading: [number, number, number] = [...consoleProfile.corrections.grading];

        grading[channel] = value;

        return { ...consoleProfile, corrections: { ...consoleProfile.corrections, grading } };
      },
    })
  ),
];
