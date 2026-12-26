import { formatDegrees } from "@xrf/format";
import { clamp, toDegrees } from "@xrf/math";

import { DEFAULT_LEVEL_FLY_OPTIONS, ILevelFlyOptions } from "@/core/level/lib/camera/level-fly-options";

/**
 * Camera lens and input options of a level view.
 */
export interface ILevelCameraOptions extends ILevelFlyOptions {
  /** Vertical field of view in degrees. */
  fieldOfView: number;
}

/**
 * Camera options of a new view.
 */
export const DEFAULT_LEVEL_CAMERA_OPTIONS: ILevelCameraOptions = {
  ...DEFAULT_LEVEL_FLY_OPTIONS,
  fieldOfView: 67.5,
};

/**
 * Range and step of each camera option.
 */
export const LEVEL_CAMERA_LIMITS = {
  /** Degrees. Above 100 the projection distorts strongly; 5 magnifies a distant detail. */
  fieldOfView: { max: 120, min: 5, step: 1 },
  /** Speed multiplier while the modifier is held. */
  boost: { max: 20, min: 1, step: 0.5 },
  /** Radians of turn per pixel of pointer movement. */
  sensitivity: { max: 0.01, min: 0.0005, step: 0.0005 },
  /** Metres per second without the boost. */
  speed: { max: 120, min: 1, step: 1 },
} as const;

/**
 * Returns whether every option has its default value.
 */
export function isDefaultLevelCamera(options: ILevelCameraOptions): boolean {
  return (Object.keys(DEFAULT_LEVEL_CAMERA_OPTIONS) as Array<keyof ILevelCameraOptions>).every(
    (key: keyof ILevelCameraOptions) => options[key] === DEFAULT_LEVEL_CAMERA_OPTIONS[key]
  );
}

/**
 * Speed multiplier of one wheel step.
 */
const LEVEL_CAMERA_SPEED_STEP: number = 1.25;

/**
 * Returns the camera speed after a number of wheel steps.
 *
 * Each step changes it by a quarter and by at least 1 m/s, within `LEVEL_CAMERA_LIMITS`.
 *
 * @param speed - Current speed, in metres per second.
 * @param steps - Whole wheel steps, positive for faster.
 * @returns The new speed, in whole metres per second.
 */
export function stepLevelCameraSpeed(speed: number, steps: number): number {
  const { min, max } = LEVEL_CAMERA_LIMITS.speed;
  const scaled: number = Math.round(speed * LEVEL_CAMERA_SPEED_STEP ** steps);

  return clamp(steps > 0 ? Math.max(scaled, speed + steps) : Math.min(scaled, speed + steps), min, max);
}

/**
 * Formats the pointer sensitivity as degrees of turn per pixel.
 */
export function formatCameraSensitivity(sensitivity: number): string {
  return `${formatDegrees(toDegrees(sensitivity), 2)} a pixel`;
}

/**
 * Reads stored camera options.
 *
 * @param stored - Parsed stored value.
 * @returns Options within their limits, with defaults for values that are not numbers.
 */
export function toLevelCameraOptions(stored: unknown): ILevelCameraOptions {
  const source: Partial<Record<keyof ILevelCameraOptions, unknown>> =
    typeof stored === "object" && stored !== null ? stored : {};

  function toValue(key: keyof typeof LEVEL_CAMERA_LIMITS): number {
    const value: unknown = source[key];
    const { min, max } = LEVEL_CAMERA_LIMITS[key];

    return typeof value === "number" && Number.isFinite(value)
      ? clamp(value, min, max)
      : DEFAULT_LEVEL_CAMERA_OPTIONS[key];
  }

  return {
    boost: toValue("boost"),
    fieldOfView: toValue("fieldOfView"),
    sensitivity: toValue("sensitivity"),
    speed: toValue("speed"),
  };
}
