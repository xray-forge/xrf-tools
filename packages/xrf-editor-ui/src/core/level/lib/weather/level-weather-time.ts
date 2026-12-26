import { toWeatherTimeOfDay } from "@/core/level/lib/weather/weather-day";

/**
 * Formats a time of day as `HH:MM`, or as `HH:MM:SS` when precise.
 *
 * @param seconds - Seconds since midnight; other days wrap around.
 * @param isPrecise - Whether to include the seconds.
 */
export function formatLevelWeatherTime(seconds: number, isPrecise: boolean = false): string {
  const whole: number = Math.floor(toWeatherTimeOfDay(seconds));
  const parts: Array<number> = [Math.floor(whole / 3600), Math.floor(whole / 60) % 60];

  if (isPrecise) {
    parts.push(whole % 60);
  }

  return parts.map((part: number) => String(part).padStart(2, "0")).join(":");
}
