/**
 * Input options of a free camera.
 */
export interface ILevelFlyOptions {
  /** Speed in metres per second, without the boost. */
  speed: number;
  /** Speed multiplier while the modifier is held. */
  boost: number;
  /** Radians of pitch and yaw per pixel of pointer movement. */
  sensitivity: number;
}

export const DEFAULT_LEVEL_FLY_OPTIONS: ILevelFlyOptions = {
  boost: 5,
  sensitivity: 0.002,
  speed: 12,
};
