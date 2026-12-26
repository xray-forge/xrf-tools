import { Nullable } from "@xrf/types";

import { formatNumber } from "#/number";

/**
 * Formats a measurement in seconds, to two decimal places.
 *
 * @param seconds - Seconds to render, possibly absent.
 * @returns The measurement with its unit, or the placeholder with the unit when it is absent.
 */
export function formatSeconds(seconds: Nullable<number>): string {
  return `${formatNumber(seconds, 2)} s`;
}

/**
 * Formats a millisecond duration in the largest unit its rounded value reaches.
 *
 * The forms are whole milliseconds, tenths of a second, minutes with seconds, and hours with minutes. Rounding comes
 * before the choice of unit, so `59.96 s` reads `1 m 0 s`, never `60.0 s`.
 *
 * @param durationMs - Duration in milliseconds.
 * @returns The duration with its units.
 */
export function formatDuration(durationMs: number): string {
  const milliseconds: number = Math.round(durationMs);

  if (milliseconds < 1000) {
    return `${milliseconds} ms`;
  }

  const tenths: number = Math.round(durationMs / 100);

  if (tenths < 600) {
    return `${(tenths / 10).toFixed(1)} s`;
  }

  const seconds: number = Math.round(durationMs / 1000);
  const minutes: number = Math.floor(seconds / 60);

  if (minutes < 60) {
    return `${minutes} m ${seconds - minutes * 60} s`;
  }

  const hours: number = Math.floor(minutes / 60);

  return `${hours} h ${minutes - hours * 60} m`;
}

/**
 * Formats a short span, such as a frame's, to a tenth of a millisecond.
 *
 * @param durationMs - Duration in milliseconds.
 * @returns The duration in milliseconds, with its unit.
 */
export function formatMilliseconds(durationMs: number): string {
  return `${durationMs.toFixed(1)} ms`;
}

/**
 * Formats a playback position as `mm:ss`.
 *
 * @param seconds - Position or duration in seconds, as a media element reports it.
 * @returns Zero-padded `mm:ss`, or `00:00` for a negative value or the `NaN` an unloaded element reports.
 */
export function formatPlaybackTime(seconds: number): string {
  if (!Number.isFinite(seconds) || seconds < 0) {
    return "00:00";
  }

  const whole: number = Math.floor(seconds);

  return `${String(Math.floor(whole / 60)).padStart(2, "0")}:${String(whole % 60).padStart(2, "0")}`;
}
