/**
 * Source of a level's light and weather.
 */
export enum ELevelWeatherSource {
  /** Weather cycle of the level, played by the renderer. */
  WEATHER = "weather",
  /** Keyframe set by hand. */
  MANUAL = "manual",
}
